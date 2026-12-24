--TEST--
Running out of memory frees what the library has made
--EXTENSIONS--
citeprocx
--SKIPIF--
<?php if (getenv("USE_ZEND_ALLOC") === "0") die("skip needs the memory limit"); ?>
--INI--
memory_limit=4M
--FILE--
<?php
require "helper.inc";

use Citeprocx\{Document, Locale, Style};

$document = new Document(Style::parse(content("author-date.csl")), [Locale::parse(content("locales-en-US.xml"))]);
$document->addReferences([["id" => "a", "type" => "book", "title" => str_repeat("title ", 1000)]]);
$document->setUncited(["a"]);
for ($i = 0; $i < 3000; $i++) {
    $document[] = new Citeprocx\Cite("a", suffix: str_repeat("x", 2000));
}
register_shutdown_function(function () use ($document) {
    echo "\n", count($document), "\n";
    // It is still valid.
    echo strlen($document[2999]), "\n";
    $document->citations();
});
$document->update();
?>
--EXPECTF--
Fatal error: Allowed memory size of 4194304 bytes exhausted%a
3000
%d

Fatal error: Allowed memory size of 4194304 bytes exhausted%a
