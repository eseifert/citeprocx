# frozen_string_literal: true

require "citeprocx"
require "json"
require "minitest/autorun"

CASES = File.expand_path("../../cases", __dir__)

module Files
  def file(name) = File.binread(File.join(CASES, "files", name))
end
