# frozen_string_literal: true

require_relative "helper"
require "open3"
require "rbconfig"
require "tmpdir"

# Runs the quick start of the README as a program of its own.
class TestReadme < Minitest::Test
  include Files

  def test_quick_start
    code = File.read(File.join(__dir__, "../README.md"), encoding: "UTF-8")[/^```ruby\n(.*?)^```/m,
                                                                            1]
    Dir.mktmpdir do |directory|
      File.binwrite(File.join(directory, "apa.csl"), file("author-date.csl"))
      paths = $LOAD_PATH.flat_map { |path| ["-I", path] }
      output, status = Open3.capture2e(RbConfig.ruby, *paths, "-e", code, chdir: directory)

      assert_predicate status, :success?, output
      entry = "Doe, Jane. 2020. <i>On Citations</i>."
      assert_equal [entry, "0 (Doe 2020, p. 12)", entry], output.lines(chomp: true)
    end
  end
end
