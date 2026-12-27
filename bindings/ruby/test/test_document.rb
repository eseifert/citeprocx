# frozen_string_literal: true

require_relative "helper"
require "citeprocx-locales"

# What is special about this package. The texts are tested by the cases.
class TestDocument < Minitest::Test
  include Files
  include Citeprocx

  def setup
    @style = Style.parse(file("author-date.csl"))
    @locales = [Citeprocx::Locale.parse(file("locales-en-US.xml"))]
    @document = Document.new(@style, locales: @locales, format: :plain)
    @document.add_references(file("references.json"))
  end

  def test_encodings
    xml = file("notes.csl")
    [xml, xml.dup.force_encoding("UTF-8"), xml.dup.force_encoding("UTF-8").encode("UTF-16LE")]
      .each { |data| assert_equal "Notes", Style.parse(data).title }
    @document.add_references([{ id: "ü".encode("ISO-8859-1"), title: "Ä\u0000B" }])
    @document.push("ü")
    @document.update

    assert_equal "(“Ä\u0000B”)", @document[0]
    assert_equal Encoding::UTF_8, @document[0].encoding
    assert_raises(ArgumentError) { @document.push("\xFF") }
  end

  def test_wrong_options
    error = assert_raises(InvalidError) { Document.new(@style, locales: []) }
    assert_match(/en-US.*citeprocx-locales/, error.message)
    error = assert_raises(ArgumentError) { Document.new(@style, locales: @locales, format: :word) }
    assert_match(/html, plain/, error.message)
  end

  def test_pending_edits
    assert_match(/update/, assert_raises(RuntimeError) { @document.bibliography }.message)
    @document.update
    @document << "doe"
    assert_raises(RuntimeError) { @document[0] }
    assert_raises(RuntimeError) { @document.to_a }
    changes = @document.update

    assert_equal({ 0 => "(Doe 2020)" }, changes.citations)
    assert_equal "(Doe 2020, p. 3)", @document.render(Cite.new("doe", locator: "3"))
    # An edit that fails changes nothing.
    assert_raises(InvalidError) { @document << "unknown" }
    assert_equal "(Doe 2020)", @document[0]
    @document << Cite.new("doe", suffix: "x" * 10_000_000)
    assert_raises(LimitError) { @document.update }
    assert_raises(RuntimeError) { @document[0] }
  end

  def test_works_like_an_array
    @document.push("doe").push(["mueller", Cite.new("tanaka", locator: "3")])
    @document.insert(0, "none", note: 1)
    @document.insert(-1, "doe-b")
    @document.update

    assert_equal ["(“A <script>alert(1)</script> page”)", "(Doe 2020a)",
                  "(Müller et al. 2019; 田中 n.d., p. 3)", "(Doe 2020b)"], @document.to_a
    assert_equal [4, "(Doe 2020b)", nil, nil],
                 [@document.size, @document[-1], @document[4], @document[-5]]
    assert_equal(2, @document.count { |text| text.include?("Doe") })
    assert_equal 4, @document.each.size
    [-> { @document[4] = "doe" }, -> { @document.delete_at(-5) }, -> { @document.move(0, 4) }]
      .each { |edit| assert_raises(IndexError, &edit) }
    assert_raises(RangeError) { @document.set_note(0, 2**32) }
    @document[-1] = "doe"
    @document.delete_at(0)
    @document.update

    assert_equal "(Doe 2020)", @document.to_a.last
  end

  def test_close
    document = Document.open(@style, locales: @locales) { |opened| opened.tap(&:update) }

    assert_predicate document, :closed?
    document.close
    assert_match(/closed/, assert_raises(RuntimeError) { document.update }.message)
    assert_raises(NoMethodError) { document.dup }
  end

  def test_bibliography_without_a_document
    references = JSON.parse(file("references.json"), symbolize_names: true)
    entries = Citeprocx.render_bibliography(@style, references, locales: @locales, format: :plain)

    assert_equal %w[doe doe-b mueller tanaka none], entries.map(&:id)
    assert_equal "Doe, Jane. 2020a. On Citations.", entries.first.text
    assert_raises(LimitError) do
      Citeprocx.render_bibliography(@style, references, locales: @locales,
                                                        limits: { references: 2 })
    end
  end

  def test_links_and_labels
    # An entry that has blocks of its own has no left margin.
    linked = Style.parse(file("numeric.csl").sub(' display="block"', ""))
    data = %w[a b].map { |id| { id:, type: "book", title: id, DOI: "10.1/#{id}" } }
    [nil, "https://doi.org/10.1/b"].each do |target|
      options = { locales: @locales, links: !target.nil? }
      entries = Citeprocx.render_bibliography(linked, data, **options)

      assert_equal %w([1] [2]), entries.map(&:label)
      assert_equal options[:links], entries.last.text.include?("<a href=\"https://doi.org/10.1/b\">")
      text = Document.new(linked, format: :runs, **options).render_each(data).last.text
      runs = Citeprocx.parse_runs(text)

      assert_equal [target], runs.filter_map { |run| [run.link] if run.text == "10.1/b" }.flatten(1)
    end
  end

  def test_locales_are_parsed_once
    find = -> { Locales::AVAILABLE.map { |lang| Locales.for_style(@style, lang:) } }
    first, *others = Array.new(4) { Thread.new(&find) }.map(&:value)
    others.each do |other|
      first.flatten.zip(other.flatten) { |a, b| assert_same a, b }
    end
  end

  def test_locales_for_the_language_of_the_document
    german = Locale.parse(file("locales-en-US.xml").sub("en-US", "de-DE").gsub(">and<", ">und<"))
    finder = Struct.new(:locales).new({ "de-DE" => [german], nil => @locales })
    def finder.for_style(_style, lang:) = locales.fetch(lang)
    data = { id: "a", type: "book", title: "A", author: [{ family: "Doe" }, { family: "Roe" }] }
    { "de-DE" => "und Roe", nil => "and Roe" }.each do |lang, names|
      entries = Citeprocx.render_bibliography(@style, [data], locales: finder, lang:)

      assert_includes entries.first.text, names
    end
  end

  def test_render_each
    @document << "doe"
    references = file("references.json")
    each = @document.render_each(references)

    # Two works by Doe from 2020 need no letters if they stand alone.
    assert_equal ["(Doe 2020)", "(Doe 2020)"], each.first(2).map(&:citation)
    assert_equal Rendered.new("(Doe 2020)", "Doe, Jane. 2020. On Citations.", ""), each.first
    assert_empty @document.render_each([])
    # The edit from above still waits for its update.
    assert_match(/update/, assert_raises(RuntimeError) { @document[0] }.message)
    @document.update
    @document.render_each(references)

    assert_equal ["(Doe 2020)", 1], [@document[0], @document.bibliography.size]
    assert_raises(SyntaxError) { @document.render_each("[") }
  end

  def test_threads
    references = file("references.json")
    render = -> { Citeprocx.render_bibliography(@style, references, locales: @locales) }
    expected = render.call
    threads = Array.new(8) do
      Thread.new do
        25.times do
          raise "different" unless render.call == expected

          @document << "doe"
          @document.update
        end
      end
    end
    threads.each(&:join)

    assert_equal 200, @document.size
  end

  def test_memory
    skip "only Linux tells it" unless File.exist?("/proc/self/status")
    references = file("references.json")
    xml = file("author-date.csl")
    work = lambda do
      400.times do |i|
        # None of them is closed.
        document = Document.new(Style.parse(xml), locales: @locales)
        document.add_references(references)
        document << Cite.new("doe", suffix: "x" * 100_000)
        document.update
        GC.start if (i % 50).zero?
      end
      GC.start
      File.read("/proc/self/status")[/VmRSS:\s+(\d+)/, 1].to_i
    end
    before = 2.times.map { work.call }.last

    # Without freeing them, it would be at least 160 MB.
    assert_operator work.call - before, :<, 50_000
  end
end
