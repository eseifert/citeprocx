# frozen_string_literal: true

require "json"

module Citeprocx
  # References are a hash with the names of CSL-JSON, a list of them, or CSL-JSON.
  # The keys can be strings or symbols.
  def self.json_of(value)
    value.is_a?(String) ? value : JSON.generate(value)
  end
  private_class_method :json_of

  # The terms, dates and punctuation of a language. It never changes, so any number
  # of threads can use it.
  class Locale
    # Reads a locale file, such as `locales-en-US.xml`.
    def self.load(path, limits: nil) = parse(File.binread(path), limits:)

    # Reads the content of a locale file.
    def self.parse(xml, limits: nil) = new(xml, limits)
    private_class_method :new

    def initialize(xml, limits)
      Citeprocx.send(:with_limits, limits) do |raw|
        @handle = Library::LocaleHandle.new(Library.make(:locale_parse, *Library.text(xml), raw))
      end
      @lang = Library.string(:locale_lang, @handle).freeze
      freeze
    end

    # The language, such as `"de-AT"`.
    attr_reader :lang

    def inspect = "#<#{self.class} #{lang}>"

    # For this package only.
    attr_reader :handle
  end

  # A compiled style. It never changes, so any number of documents and threads can
  # use it. Compile a style once and keep it.
  class Style
    # Reads and compiles a style file.
    def self.load(path, limits: nil) = parse(File.binread(path), limits:)

    # Compiles the content of a style file.
    #
    # Many styles for single journals only name another style. For them, `parent` is
    # the address of the one to load instead.
    def self.parse(xml, limits: nil)
      Citeprocx.send(:with_limits, limits) do |raw|
        new(Library.make(:style_parse, *Library.text(xml), raw))
      end
    end
    private_class_method :new

    def initialize(address)
      @handle = Library::StyleHandle.new(address)
      freeze
    end

    # For this package only.
    attr_reader :handle

    # The identifier, usually an address.
    def id = Library.string(:style_id, @handle) || ""

    # The name for a list of styles.
    def title = Library.string(:style_title, @handle) || ""

    # The identifier of the style to use instead of this one, or nil.
    def parent = Library.string(:style_parent, @handle)

    # The language that the style is meant for, or nil. If a style only names its
    # parent, pass this language to the document.
    def default_locale = Library.string(:style_default_locale, @handle)

    # Whether citations belong into footnotes or endnotes.
    def uses_notes? = Library.style_uses_notes(@handle)

    def bibliography? = Library.style_has_bibliography(@handle)

    # Whether all lines of a bibliography entry but the first are indented. The
    # application lays out the entries, so it has to do this, and also what the next
    # three methods tell.
    def hanging_indent? = Library.style_hanging_indent(@handle)

    # The space between two entries, as a multiple of the height of a line.
    def entry_spacing = Library.style_entry_spacing(@handle)

    # The distance of the lines, as a multiple of the height of a line.
    def line_spacing = Library.style_line_spacing(@handle)

    # Where the first field of an entry stands, such as its number, or nil. With
    # :flush, it starts at the margin of the text, and the rest is aligned next to
    # it. With :margin, it stands in the margin.
    def second_field_align = [nil, :flush, :margin][Library.style_second_field_align(@handle)]

    # Problems that do not keep the style from working.
    def warnings = Library.take(Library.make(:style_warnings, @handle))

    # The languages of the locale files that a document needs, the most important
    # one first. If a file is missing, its terms come from the next one. The codes
    # are safe to use in file names. The language of the document is that of the
    # style unless it is given.
    def locales(lang = nil)
      Library.take(Library.make(:style_locales, @handle, *Library.text(lang)))
    end

    # CSL-M: names of modules that could hold rules for these references. Load those
    # that exist, add them with `with_modules`, and ask again, because a module can
    # refer to another one.
    def modules(references, lang: nil)
      json = Library.text(Citeprocx.send(:json_of, references))
      list = Library.make(:references_parse, *json, nil)
      Library.take(Library.make(:style_modules, @handle, *Library.text(lang), list))
    ensure
      Library.references_free(list) if list
    end

    # CSL-M: returns a style that also has these modules. The hash has the content of
    # the files by the names of the modules.
    def with_modules(modules, limits: nil)
      style = self.class.send(:new, Library.style_copy(@handle))
      Citeprocx.send(:with_limits, limits) do |raw|
        modules.each do |name, xml|
          texts = [*Library.text(String(name)), *Library.text(xml)]
          Library.style_add_module(style.handle, *texts, raw)
        end
      end
      style
    end

    def inspect = "#<#{self.class} #{id}>"
  end
end
