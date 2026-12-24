# frozen_string_literal: true

require_relative "lib/citeprocx/version"

# There is one gem for each platform, with the library for it. CITEPROCX_PLATFORM
# names the platform, by default the one on which the gem is built.
Gem::Specification.new do |spec|
  spec.name = "citeprocx"
  spec.version = Citeprocx::VERSION
  spec.platform = ENV["CITEPROCX_PLATFORM"] || Gem::Platform.local
  spec.summary = "Processor for the Citation Style Language (CSL)"
  spec.description = "Turns references in CSL-JSON and a citation style into citations and " \
                     "bibliographies, for whole documents and while somebody is writing."
  spec.authors = ["Erich Seifert"]
  spec.homepage = "https://github.com/eseifert/citeprocx"
  spec.licenses = ["MIT", "Apache-2.0"]
  spec.metadata = {
    "source_code_uri" => "https://github.com/eseifert/citeprocx/tree/main/bindings/ruby",
    "changelog_uri" => "https://github.com/eseifert/citeprocx/blob/main/CHANGELOG.md",
    "rubygems_mfa_required" => "true"
  }
  spec.required_ruby_version = ">= 3.3"
  library = Dir.glob("lib/citeprocx/{lib,}citeprocx.{so,dylib,dll}", base: __dir__)
  raise "lib/citeprocx must contain one library, not #{library.size}" if library.size != 1

  spec.files = Dir.glob(%w[lib/**/*.rb sig/*.rbs README.md LICENSE*], base: __dir__) + library
  spec.add_dependency "ffi", "~> 1.17"
end
