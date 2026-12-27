# frozen_string_literal: true

require "citeprocx"

module Citeprocx
  # The locales of the Citation Style Language (CSL). The files come from
  # https://github.com/citation-style-language/locales and are licensed under
  # CC BY-SA 3.0.
  module Locales
    VERSION = "0.6.0"

    DIRECTORY = File.join(__dir__, "locales")
    private_constant :DIRECTORY

    # The languages for which there is a file, such as `"en-US"`.
    AVAILABLE = Dir.children(DIRECTORY).filter_map { |name| name[/\Alocales-(.+)\.xml\z/, 1] }
                   .sort.freeze

    # Parsed locales never change, so all documents and threads can share them.
    @parsed = {}
    @lock = Mutex.new

    # Returns the XML for one of the available languages.
    def self.read(lang)
      raise ArgumentError, "there is no locale #{lang}" unless AVAILABLE.include?(lang)

      File.binread(File.join(DIRECTORY, "locales-#{lang}.xml"))
    end

    # Returns the locales that a document with this style needs. The language of the
    # document is that of the style unless it is given.
    def self.for_style(style, lang: nil)
      names = style.locales(lang) & AVAILABLE
      @lock.synchronize { names.map { |name| @parsed[name] ||= Locale.parse(read(name)) } }
    end
  end
end
