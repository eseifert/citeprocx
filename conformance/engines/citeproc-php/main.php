<?php
// Adapter for citeproc-php. Protocol: see conformance/adapter/src/lib.rs.
// It only renders whole documents, for the speed comparison.

declare(strict_types=1);

use Seboettg\CiteProc\CiteProc;

require $argv[1];
error_reporting(0);
ini_set('memory_limit', '-1');

function render(stdClass $job): array
{
    if ($job->work !== 'document') {
        throw new InvalidArgumentException("unsupported: {$job->work}");
    }
    $processor = new CiteProc($job->style);
    // One call with all citations is the fastest way that it offers.
    $groups = array_map(fn($citation) => $citation->citationItems, $job->citations);
    $citations = $processor->render($job->items, 'citation', $groups, true);
    return [
        'citations' => $citations,
        'bibliography' => $processor->render($job->items, 'bibliography'),
    ];
}

while (($line = fgets(STDIN)) !== false) {
    try {
        $job = json_decode($line, false, 512, JSON_THROW_ON_ERROR);
        $start = hrtime(true);
        $answer = render($job);
        $answer['elapsed_us'] = (hrtime(true) - $start) / 1000;
    } catch (Throwable $error) {
        $answer = ['error' => get_class($error) . ': ' . $error->getMessage()];
    }
    echo json_encode($answer, JSON_INVALID_UTF8_SUBSTITUTE), "\n";
}
