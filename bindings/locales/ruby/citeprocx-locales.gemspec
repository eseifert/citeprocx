# frozen_string_literal: true

Gem::Specification.new do |spec|
  spec.name = "citeprocx-locales"
  spec.version = File.read(File.join(__dir__, "lib/citeprocx/locales.rb"))[/VERSION = "(.+)"/, 1]
  spec.summary = "The locales of the Citation Style Language (CSL) for citeprocx"
  spec.authors = ["Erich Seifert"]
  spec.homepage = "https://github.com/eseifert/citeprocx"
  spec.licenses = ["CC-BY-SA-3.0", "MIT", "Apache-2.0"]
  spec.metadata = {
    "source_code_uri" => "https://github.com/eseifert/citeprocx/tree/main/bindings/locales/ruby",
    "rubygems_mfa_required" => "true"
  }
  spec.required_ruby_version = ">= 3.3"
  spec.files = Dir.glob(%w[lib/**/*.rb lib/citeprocx/locales/*.xml README.md NOTICE], base: __dir__)
  spec.add_dependency "citeprocx", "= #{spec.version}"
end
