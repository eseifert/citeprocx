# frozen_string_literal: true

module Citeprocx
  # The forms of the texts of a document.
  FORMATS = %i[html plain latex typst rtf markdown restructuredtext runs].freeze

  # The citations and the bibliography of a document.
  #
  # Edits are cheap and only collected. `update` renders them and tells which texts
  # are new. Reading a text before that is an error, because it could be out of date.
  #
  # A document can be used by several threads, but only one at a time gets to work
  # with it.
  class Document
    include Enumerable

    # Makes a document and closes it at the end of the block.
    def self.open(style, **)
      document = new(style, **)
      return document unless block_given?

      begin
        yield document
      ensure
        document.close
      end
    end

    # The locales are those that `Style#locales` lists, in any order, or an object that
    # finds them with `for_style`, such as `Citeprocx::Locales`. The language is that of
    # the style unless it is given. An array has to be made for the same language, or the
    # terms come out in another one. With `links`, the variables `URL`, `DOI`,
    # `PMID` and `PMCID` become links.
    def initialize(style, locales:, lang: nil, format: :html, links: false, limits: nil)
      @mutex = Mutex.new
      @pending = false
      form = FORMATS.index(format)
      raise ArgumentError, "the format must be one of #{FORMATS.join(", ")}" unless form

      settings = settings(style, locales, lang)
      Citeprocx.send(:with_limits, limits) do |raw|
        address = Library.make(:document_new, style.handle, *settings, form, raw)
        @handle = Library::DocumentHandle.new(address)
      end
      Library.document_set_links(@handle, true) if links
    end

    # Two objects would have one handle, but two locks.
    undef_method :dup, :clone

    # Frees the document. It cannot be used any more.
    def close
      @mutex.synchronize do
        @handle&.free
        @handle = nil
      end
    end

    def closed? = @handle.nil?

    # Changes the style and the language, but keeps everything else.
    def set_style(style, locales:, lang: nil)
      settings = settings(style, locales, lang)
      edit(:document_set_style, style.handle, *settings)
    end

    # Adds a reference or a list of them. One with a known id replaces the old one.
    # They only appear in the bibliography if they are cited or listed as uncited.
    def add_references(references)
      edit(:document_add_json, *Library.text(Citeprocx.send(:json_of, references)))
    end

    # Removes a reference that is no longer cited.
    def remove_reference(id) = edit(:document_remove_reference, *Library.text(String(id)))

    # Sets the references that stand in the bibliography without a citation.
    def uncited=(ids)
      texts = ids.map { |id| Library.text(String(id)) }
      pointers = texts.map { |text, size| FFI::MemoryPointer.new([size, 1].max).put_bytes(0, text) }
      lengths = FFI::MemoryPointer.new(:size_t, [texts.size, 1].max)
      lengths.write_array_of_uint64(texts.map(&:last))
      edit(:document_set_uncited, addresses(pointers), lengths, texts.size)
    end

    # Sets short forms for titles, places, institutions and numbers. There is a list
    # for each jurisdiction and one for all others:
    # `{ default: { "container-title": { "Journal of Biology": "J. Biol." } } }`
    def abbreviations=(lists)
      edit(:document_set_abbreviations, *Library.text(Citeprocx.send(:json_of, lists)))
    end

    # Sets what is shown of fields that the data has in several languages.
    def languages=(languages)
      languages.open { |raw| edit(:document_set_languages, raw) }
    end

    # The number of citations.
    def size = open { |handle| Library.document_citation_count(handle) }
    alias length size

    def empty? = size.zero?

    # Adds a citation at the end. It can be the id of a reference, a cite with a
    # locator, a list of both, or a citation.
    def push(citation, note: nil)
      Citation.from(citation, note:).open { |raw| edit(:document_push_citation, raw) }
      self
    end
    alias << push

    # Adds a citation in front of the one with this index, or behind it if the index
    # is negative, as in arrays.
    def insert(index, citation, note: nil)
      Citation.from(citation, note:).open do |raw|
        edit_at(:document_insert_citation, index, raw, room: 1)
      end
      self
    end

    # Puts another citation at the place of the one with this index.
    def []=(index, citation)
      Citation.from(citation).open { |raw| edit_at(:document_replace_citation, index, raw) }
    end

    # Removes a citation.
    def delete_at(index) = edit_at(:document_remove_citation, index)

    # Moves a citation, so that it has the index `to` afterwards.
    def move(from, to)
      change do |handle|
        Library.document_move_citation(handle, position(handle, from), position(handle, to))
      end
    end

    # Changes the number of the note in which a citation stands.
    def set_note(index, note)
      raise RangeError, "#{note} is no number of a note" unless (0..0xffff_ffff).cover?(note)

      edit_at(:document_set_note, index, note)
    end

    # Renders everything that has changed since the last update. If one citation or
    # entry exceeds a limit, the error names it. The document can be used again after
    # the cause is corrected.
    def update
      open do |handle|
        changes = Library.make(:document_update, handle)
        @pending = false
        Changes.new(
          citations: pairs(:changes_citations, :changes_citation_texts, changes),
          entries: pairs(:changes_entries, :changes_entry_texts, changes),
          order: Library.changes_order(changes)
        )
      ensure
        Library.changes_free(changes) if changes
      end
    end

    # The text of the citation with this index, or nil if there is none.
    def [](index)
      read do |handle|
        size = Library.document_citation_count(handle)
        index += size if index.negative?
        Library.string(:document_citation, handle, index) if (0...size).cover?(index)
      end
    end

    # The texts of all citations.
    def to_a
      read { |handle| Library.take(Library.make(:document_citations, handle)) }
    end
    alias citations to_a

    # Goes through the texts of all citations.
    def each(&)
      return enum_for(:each) { size } unless block_given?

      to_a.each(&)
      self
    end

    # The entries, or none if the style has no bibliography.
    def bibliography
      read do |handle|
        ids, texts = Library.lists(2, :document_bibliography, handle)
        labels = Library.take(Library.make(:document_labels, handle))
        ids.zip(texts, labels).map { |values| Entry.new(*values) }
      end
    end

    # Renders a citation without adding it, for example for a preview. The references
    # must belong to the bibliography since the last update.
    def render(citation, note: nil)
      Citation.from(citation, note:).open do |raw|
        read do |handle|
          Library.take(Library.make(:document_render_citation, handle, raw)).first
        end
      end
    end

    # Renders each reference as if it were the only one in a document. This is for
    # lists whose items stand on their own, such as the results of a search. The
    # document does not get the references, and those that it has make no difference.
    #
    # One that exceeds a limit has a `LimitError` in its place, which is returned and
    # not raised.
    def render_each(references)
      json = Library.text(Citeprocx.send(:json_of, references))
      lists = open { |raw| Library.lists(4, :document_render_each_json, raw, *json) }
      lists.transpose.map do |*texts, error|
        error.empty? ? Rendered.new(*texts) : LimitError.new(error)
      end
    end

    def inspect = "#<#{self.class}#{" (closed)" if closed?}>"

    private

    # Yields the handle while no other thread can use it.
    def open
      @mutex.synchronize do
        raise "the document is closed" unless @handle

        yield @handle
      end
    end

    def read
      open do |handle|
        raise "the document has edits, call update to render them" if @pending

        yield handle
      end
    end

    def change
      open do |handle|
        yield handle
        @pending = true
      end
      nil
    end

    def edit(name, *values)
      change { |handle| Library.public_send(name, handle, *values) }
    end

    def edit_at(name, index, *values, room: 0)
      change do |handle|
        Library.public_send(name, handle, position(handle, index, room), *values)
      end
    end

    # Negative indices count from the end, as in arrays.
    def position(handle, index, room = 0)
      size = Library.document_citation_count(handle) + room
      found = index.negative? ? index + size : index
      return found if (0...size).cover?(found)

      raise IndexError, "there is no citation #{index}"
    end

    def pairs(positions, texts, changes)
      all = Library.texts(Library.public_send(texts, changes))
      Library.positions(positions, changes).zip(all).to_h
    end

    # Checks the locales and returns the arguments for the language and for them.
    def settings(style, locales, lang)
      wanted = style.locales(lang)
      locales = locales.for_style(style, lang:) if locales.respond_to?(:for_style)
      locales = locales.to_a
      if locales.none? { |locale| wanted.include?(locale.lang) }
        raise InvalidError, "none of the locales #{wanted.join(", ")} was given; load their " \
                            "files, or install citeprocx-locales and use Citeprocx::Locales"
      end
      [*Library.text(lang), addresses(locales.map(&:handle)), locales.size]
    end

    # The array keeps the pointers alive.
    def addresses(pointers)
      array = FFI::MemoryPointer.new(:pointer, [pointers.size, 1].max)
      array.write_array_of_pointer(pointers)
      array.instance_variable_set(:@pointers, pointers)
      array
    end
  end

  # Renders a bibliography with all of these references.
  def self.render_bibliography(style, references, locales:, lang: nil, format: :html,
                               links: false, limits: nil)
    json = Library.text(json_of(references))
    with_limits(limits) do |raw|
      list = Library.make(:references_parse, *json, raw)
      Document.open(style, locales:, lang:, format:, links:, limits:) do |document|
        document.send(:edit, :document_add_references, list)
        document.uncited = Library.take(Library.make(:references_ids, list))
        document.update
        document.bibliography
      end
    ensure
      Library.references_free(list) if list
    end
  end
end
