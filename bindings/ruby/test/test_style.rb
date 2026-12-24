# frozen_string_literal: true

require_relative "helper"

class TestStyle < Minitest::Test
  include Files
  include Citeprocx

  def setup
    @style = Style.parse(file("author-date.csl"))
  end

  def test_layout_of_the_bibliography
    layout = lambda do |style|
      [style.hanging_indent?, style.entry_spacing, style.line_spacing, style.second_field_align]
    end
    assert_equal [true, 1, 1, nil], layout.call(@style)
    xml = file("numeric.csl")

    assert_equal [false, 1, 1, :flush], layout.call(Style.parse(xml))
    xml = xml.sub('"flush"', '"margin" entry-spacing="0" line-spacing="2"')

    assert_equal [false, 0, 2, :margin], layout.call(Style.parse(xml))
  end

  def test_style
    assert_equal ["http://example.org/styles/author-date", "Author and date", nil, "en-US"],
                 [@style.id, @style.title, @style.parent, @style.default_locale]
    assert_equal [true, false, []], [@style.bibliography?, @style.uses_notes?, @style.warnings]
    assert_equal %w[en-US], @style.locales
    assert_equal %w[de-AT de-DE en-US], @style.locales("de-AT")
    dependent = Style.load(File.join(CASES, "files/dependent.csl"))

    assert_equal [@style.id, []], [dependent.parent, dependent.warnings]
    error = assert_raises(ArgumentError) { dependent.locales }
    assert_match(/only names its parent/, error.message)
  end

  def test_broken_input
    error = assert_raises(Citeprocx::SyntaxError) { Style.parse("<style") }

    assert_kind_of Integer, error.offset
    assert_raises(LimitError) { Style.parse(file("notes.csl"), limits: { xml_bytes: 10 }) }
    error = assert_raises(ArgumentError) { Style.parse("", limits: { bytes: 10 }) }
    assert_match(/xml_bytes/, error.message)
  end

  def test_runs
    assert_equal [Run.new("a", []), Run.new("b", [:italic]), Run.new("c", %i[italic bold])],
                 Citeprocx.parse_runs("a\eib\ebc\e/\e/")
  end
end
