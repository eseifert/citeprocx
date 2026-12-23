# Adapter for citeproc-ruby. Protocol: see conformance/adapter/src/lib.rs.
# It only renders whole documents, for the speed comparison.

require 'json'
require 'citeproc'
require 'citeproc/ruby'

$VERBOSE = nil
CSL::Locale.root = ARGV.fetch(0)

def render(job)
  raise "unsupported: #{job['work']}" unless job['work'] == 'document'

  processor = CiteProc::Processor.new(style: CSL::Style.parse!(job['style']), format: 'html')
  processor.update(job['items'])
  citations = job['citations'].map do |citation|
    processor.process(citation['citationItems'].map { |item| { id: item['id'] } })
  end
  bibliography = processor.bibliography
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
