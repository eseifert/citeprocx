# Adapter for citeproc-ruby. Protocol: see conformance/adapter/src/lib.rs.
# It renders whole documents and single citations, but no edits.

require 'json'
require 'citeproc'
require 'citeproc/ruby'

$VERBOSE = nil
CSL::Locale.root = ARGV.fetch(0)

FIELDS = %w[id locator label prefix suffix suppress-author author-only].freeze

def render(job)
  raise "unsupported: #{job['work']}" unless %w[document clusters].include?(job['work'])

  # A format of the library that writes the same markup as the test suite.
  format = CiteProc::Ruby::Formats::CiteProcJS.new
  processor = CiteProc::Processor.new(style: CSL::Style.parse!(job['style']), format: format)
  processor.update(job['items'])
  clusters = job['citations']
  clusters = clusters.map { |citation| citation['citationItems'] } if job['work'] == 'document'
  citations = clusters.map do |cluster|
    processor.process(cluster.map { |item| item.slice(*FIELDS).transform_keys(&:to_sym) })
  end
  bibliography = processor.bibliography if job.fetch('bibliography', true)
  { citations: citations, bibliography: bibliography&.join }
end

$stdin.each_line do |line|
  answer =
    begin
      job = JSON.parse(line)
      start = Process.clock_gettime(Process::CLOCK_MONOTONIC)
      result = render(job)
      elapsed = Process.clock_gettime(Process::CLOCK_MONOTONIC) - start
      result.merge(elapsed_us: elapsed * 1e6)
    rescue StandardError, NotImplementedError => e
      { error: "#{e.class}: #{e.message}" }
    end
  $stdout.puts(JSON.generate(answer))
  $stdout.flush
end
