# frozen_string_literal: true

require_relative "helper"

# Runs the cases that all packages have in common.
class TestCases < Minitest::Test
  include Files

  Dir[File.join(CASES, "*.json")].each do |path|
    define_method(:"test_#{File.basename(path, ".json").tr("-", "_")}") do
      run_case(JSON.parse(File.read(path), symbolize_names: true))
    end
  end

  def run_case(value)
    @references = JSON.parse(file(value[:references]))
    @limits = value[:limits]
    format = value.fetch(:format, "html").to_sym
    links = value.fetch(:links, false)
    document = Citeprocx::Document.new(style(value), format:, links:, limits: @limits,
                                                     **options(value))
    document.add_references(@references)
    document.languages = languages(value[:languages]) if value[:languages]
    document.abbreviations = value[:abbreviations] if value[:abbreviations]
    value.fetch(:steps, []).each { |step| check(step, answer(document, step)) }
    entries = document.bibliography

    assert_equal value[:citations], document.to_a
    assert_equal(value[:bibliography], entries.map { |entry| entry.to_h.values })
    texts = document.to_a + entries.map(&:text)
    assert_equal(value[:runs], texts.map { |text| runs(text) }) if value[:runs]
  end

  def style(value)
    style = Citeprocx::Style.parse(file(value[:style]), limits: @limits)
    known = value.fetch(:modules, {}).transform_keys(&:to_s)
    names = style.modules(@references, lang: value[:lang])
    style.with_modules(known.slice(*names).transform_values { |name| file(name) }, limits: @limits)
  end

  def options(value)
    locales = value[:locales].map { |name| Citeprocx::Locale.parse(file(name)) }
    { locales:, lang: value[:lang] }
  end

  def check(step, answer)
    step[:expect].nil? ? assert_nil(answer) : assert_equal(step[:expect], answer)
  end

  def answer(document, step)
    act(document, step)
  rescue Citeprocx::Error => e
    error(e)
  end

  def error(error) = { error: error.class.name[/(\w+)Error/, 1].downcase }

  def act(document, step)
    citation = citation(step[:citation]) if step[:citation]
    index = step[:index]
    case step[:do]
    when "add_references" then document.add_references(step[:references])
    when "remove_reference" then document.remove_reference(step[:id])
    when "set_uncited" then document.uncited = step[:ids]
    when "append" then document.push(citation)
    when "insert" then document.insert(index, citation)
    when "replace" then document[index] = citation
    when "remove" then document.delete_at(index)
    when "move" then document.move(step[:from], step[:to])
    when "set_note" then document.set_note(index, step[:note])
    when "set_style" then document.set_style(style(step), **options(step))
    when "render" then return { text: document.render(citation) }
    when "render_each"
      each = document.render_each(step[:references])
      return { each: each.map { |x| x.is_a?(Citeprocx::Error) ? error(x) : x.to_h.values } }
    when "update" then return changes(document.update)
    else flunk("unknown step #{step[:do]}")
    end
    nil
  end

  def changes(changes)
    { citations: changes.citations.to_a, entries: changes.entries.to_a, order: changes.order? }
  end

  def citation(value)
    if value.is_a?(Hash) && value.key?(:cites)
      cites = value[:cites].map { |cite| cite(cite) }
      return Citeprocx::Citation.new(cites, note: value[:note] || 0)
    end

    value.is_a?(Array) ? value.map { |cite| cite(cite) } : cite(value)
  end

  def cite(value)
    return value unless value.is_a?(Hash)

    value[:authors] = value[:authors].to_sym if value[:authors]
    Citeprocx::Cite.new(value.delete(:id), **value)
  end

  def languages(value)
    lists, groups = value.partition { |_, content| content.is_a?(Array) }.map(&:to_h)
    groups.transform_values! do |versions|
      versions[:main] = versions[:main].to_sym if versions[:main]
      Citeprocx::Versions.new(**versions)
    end
    Citeprocx::Languages.new(**lists, **groups)
  end

  def runs(text)
    Citeprocx.parse_runs(text).map { |run| [run.text, run.looks.map(&:to_s), run.link.to_s] }
  end
end
