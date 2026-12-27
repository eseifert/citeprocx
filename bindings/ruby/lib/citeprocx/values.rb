# frozen_string_literal: true

module Citeprocx
  # A reference within a citation. The label is the kind of locator, for example
  # `"chapter"`, and pages if it is missing. The prefix and the suffix may contain
  # the same markup as a title. The authors are `:shown`, `:hidden` as in "(1999)",
  # or the `:only` thing that is shown. For "Doe (1999)", cite the reference with
  # `:only` and then with `:hidden`.
  class Cite < Data.define(:id, :locator, :label, :prefix, :suffix, :authors)
    AUTHORS = %i[shown hidden only].freeze

    def self.new(id, locator: nil, label: nil, prefix: nil, suffix: nil, authors: :shown)
      super(id:, locator:, label:, prefix:, suffix:, authors:)
    end
  end

  # One or more references that are cited at the same place. The note is the number
  # of a footnote or endnote, or zero in the text.
  class Citation < Data.define(:cites, :note)
    def self.new(*cites, note: 0)
      super(cites: cites.flatten.freeze, note:)
    end

    # Accepts everything that can be cited.
    def self.from(value, note: nil)
      return new(value, note: note || 0) unless value.is_a?(Citation)

      note ? value.with(note:) : value
    end

    # Yields a handle.
    def open
      raise RangeError, "#{note} is no number of a note" unless (0..0xffff_ffff).cover?(note)

      handle = Library.citation_new(note)
      cites.each { |cite| add(handle, cite) }
      yield handle
    ensure
      Library.citation_free(handle) if handle
    end

    private

    def add(handle, cite)
      return Library.citation_add(handle, *Library.text(String(cite))) unless cite.is_a?(Cite)

      Library.citation_add(handle, *Library.text(String(cite.id)))
      [cite.locator, cite.label, cite.prefix, cite.suffix].each_with_index do |value, part|
        Library.citation_set(handle, part, *Library.text(String(value))) if value
      end
      authors = Cite::AUTHORS.index(cite.authors)
      raise ArgumentError, "the authors must be one of #{Cite::AUTHORS.join(", ")}" unless authors

      Library.citation_set_authors(handle, authors) if authors.positive?
    end
  end

  # An entry of the bibliography. The label is what stands in the left margin, for
  # example `"[1] "`, without markup. It is empty if the style has no such part, and
  # it is also in the text.
  Entry = Data.define(:id, :text, :label) do
    def initialize(id:, text:, label: "") = super
  end

  # A reference as it looks without any others. The text and the label are those of
  # its entry in the bibliography, or empty if the style has none.
  Rendered = Data.define(:citation, :text, :label)

  # What an update has changed. The citations and the entries are hashes with the
  # new texts by their positions. The order is true if entries of the bibliography
  # were added, removed or moved.
  Changes = Data.define(:citations, :entries, :order) do
    alias_method :order?, :order
  end

  # What is shown of a field that the data has in several languages. The original
  # also stands in for a main version that the data does not have. The others are
  # further versions behind the main one, each between two texts: `[" [", "]"]`.
  Versions = Data.define(:main, :original, :transliteration, :translation) do
    def initialize(main: :original, original: nil, transliteration: nil, translation: nil) = super
  end

  # What a document shows of fields that the data has in several languages, as in
  # the `multi` objects of Jurism. The first three are lists of tags such as
  # `"ja-alalc97"`, the preferred one first. The others are Versions.
  Languages = Data.define(:transliterations, :translations, :sorting, :persons, :institutions,
                          :titles, :journals, :publishers, :places) do
    def initialize(transliterations: [], translations: [], sorting: [], persons: nil,
                   institutions: nil, titles: nil, journals: nil, publishers: nil, places: nil)
      super
    end

    # Yields a handle.
    def open
      handle = Library.languages_new
      [transliterations, translations, sorting].each.with_index(1) do |tags, version|
        tags.each { |tag| Library.languages_add(handle, version, *Library.text(tag)) }
      end
      [persons, institutions, titles, journals, publishers, places]
        .each_with_index { |versions, fields| show(handle, fields, versions) if versions }
      yield handle
    ensure
      Library.languages_free(handle) if handle
    end

    private

    def show(handle, fields, versions)
      names = %i[original transliteration translation]
      main = names.index(versions.main)
      raise ArgumentError, "main must be one of #{names.join(", ")}" unless main

      Library.languages_set_main(handle, fields, main)
      names.each_with_index do |name, version|
        prefix, suffix = versions.public_send(name)
        next unless prefix || suffix

        texts = [*Library.text(prefix), *Library.text(suffix)]
        Library.languages_show(handle, fields, version, *texts)
      end
    end
  end

  # Limits are hashes with some of these names. They are upper bounds for untrusted
  # input, counted in bytes and items and not in time, so that the same input always
  # gives the same result. The defaults leave ample room above all published styles.
  #
  # * `xml_bytes`, `xml_elements`, `xml_depth`: size of a style or locale file
  # * `macro_depth`: nesting of macro calls in a style
  # * `json_bytes`, `json_depth`, `references`: size of the references that are
  #   added at once
  # * `render_steps`: work for one cite or bibliography entry
  # * `average_render_steps`: work for all cites and entries of one update, on average
  # * `disambiguation_steps`: work to tell the ambiguous cites of a document apart
  # * `average_disambiguation_steps`: what each reference adds to it
  # * `output_bytes`: size of one citation or bibliography entry, without markup
  # * `document_bytes`: size of all texts that a document keeps
  LIMITS = %i[
    xml_bytes xml_elements xml_depth macro_depth json_bytes json_depth references render_steps
    average_render_steps disambiguation_steps average_disambiguation_steps output_bytes
    document_bytes
  ].freeze

  # Yields a handle for limits, or nil for the defaults.
  def self.with_limits(limits)
    return yield(nil) if limits.nil? || limits.empty?

    handle = Library.limits_new
    limits.each do |name, value|
      which = LIMITS.index(name)
      raise ArgumentError, "unknown limit #{name}, use #{LIMITS.join(", ")}" unless which
      raise ArgumentError, "the limit #{name} must not be negative" if value.negative?

      Library.limits_set(handle, which, value)
    end
    yield handle
  ensure
    Library.limits_free(handle) if handle
  end
  private_class_method :with_limits

  # The names of the looks of a run. `:starts_part` means that the run is the first
  # one in one of the parts whose names follow, or behind it.
  LOOKS = %i[
    italic oblique bold light small_caps underline superscript subscript starts_part paragraph
    left_margin right_inline indent
  ].freeze

  # A piece of text that looks the same everywhere. The looks are some of LOOKS, and
  # the link is the target of the link to which it belongs, or nil.
  Run = Data.define(:text, :looks, :link) do
    def initialize(text:, looks:, link: nil) = super
  end

  # Takes a text of a document with the format `:runs` apart.
  def self.parse_runs(text)
    handle = Library.make(:runs_parse, *Library.text(text))
    texts = Library.texts(Library.runs_texts(handle))
    looks = texts.empty? ? [] : Library.runs_looks(handle).read_array_of_uint32(texts.size)
    links = Library.texts(Library.runs_links(handle))
    texts.zip(looks, links).map do |run, bits, link|
      looks = LOOKS.each_with_index.filter_map { |look, bit| look if bits[bit] == 1 }
      Run.new(run, looks, (link unless link.empty?))
    end
  ensure
    Library.runs_free(handle) if handle
  end
end
