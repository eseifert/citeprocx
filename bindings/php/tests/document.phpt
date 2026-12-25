--TEST--
Documents
--EXTENSIONS--
citeprocx
--FILE--
<?php
require "helper.inc";

use Citeprocx\{Citation, Cite, Document, Format, Locale, Style};

$style = Style::parse(content("author-date.csl"));
$locales = [Locale::parse(content("locales-en-US.xml"))];
$document = new Document($style, $locales, format: Format::Plain);
$document->addReferences(json_decode(content("references.json"), true));

echo "== Arrays\n";
$document[] = "doe";
$document->add(["mueller", new Cite("tanaka", locator: "3")], note: 2);
$document->insert(0, new Citation(["none"], 1));
fails(fn () => $document[0]);
$document->update();
var_dump(count($document), isset($document[2]), isset($document[3]), isset($document[-1]));
foreach ($document as $index => $text) {
    echo "$index $text\n";
}
$document[1] = new Cite("doe", locator: "4");
var_dump($document->update()->citations);
fails(function () use ($document) { unset($document[0]); });
fails(fn () => $document[3]);
fails(fn () => $document["0"]);
fails(fn () => $document->remove(-1));
fails(fn () => $document->move(0, 3));
fails(fn () => $document->setNote(0, -1));
fails(fn () => $document->setNote(0, 1 << 32));
$document->remove(2);
$document->move(1, 0);
$document->update();
print_r($document->citations());

echo "== Errors change nothing\n";
fails(fn () => $document->add("unknown"));
fails(fn () => $document->add(["doe", 1]));
fails(fn () => $document->add(1));
fails(fn () => $document->addReferences("["));
fails(fn () => $document->addReferences([["id" => "a", "title" => "\xff"]]));
fails(fn () => $document->addReferences([new class implements JsonSerializable {
    function jsonSerialize(): mixed { throw new DomainException("mine"); }
}]));
fails(fn () => $document->setUncited([1]));
echo $document[0], "\n";
fails(fn () => $document->__construct($style, $locales));
fails(fn () => new Document($style, []));
fails(fn () => new Document($style, ["en-US"]));
fails(fn () => (new ReflectionClass(Document::class))->newInstanceWithoutConstructor()->update());
fails(fn () => clone $document);
$cite = new Cite("doe");
fails(function () use ($cite) { $cite->id = "x"; });
fails(fn () => $cite->__construct("x"));
fails(fn () => new Citation([1]));
fails(fn () => new Citeprocx\Versions(original: ["("]));

fails(fn () => $document->add("\xff"));
fails(fn () => Citeprocx\parse_runs("\xff"));
$long = new Document($style, $locales);
$long->addReferences([["id" => "a", "title" => "A"]]);
$long[] = new Cite("a", suffix: str_repeat("x", 10_000_000));
fails(fn () => $long->update());

echo "== References of PHP\n";
$ids = ["doe"];
$id = &$ids[0];
$citation = new Citation($ids);
$id = 5;
echo $document->render($citation), "\n";

echo "== Bibliography\n";
foreach (Citeprocx\render_bibliography($style, content("references.json"), $locales, format: Format::Plain) as $entry) {
    echo $entry->id, " ", strlen($entry->text) > 10 ? "ok" : $entry->text, "\n";
}
fails(fn () => Citeprocx\render_bibliography($style, content("references.json"), $locales, limits: ["references" => 1]));
var_dump(Citeprocx\render_bibliography($style, [], $locales));
?>
--EXPECT--
== Arrays
LogicException: the document has edits, call update() to render them
int(3)
bool(true)
bool(false)
bool(false)
0 (“A <script>alert(1)</script> page”)
1 (Doe 2020)
2 (Müller et al. 2019; 田中 n.d., p. 3)
array(1) {
  [1]=>
  string(16) "(Doe 2020, p. 4)"
}
LogicException: unset() would leave a gap, call remove(), which changes the numbers behind it
OutOfBoundsException: there is no citation 3, only 3
TypeError: Cannot access offset of type string on Citeprocx\Document
OutOfBoundsException: there is no citation -1, only 3
OutOfBoundsException: there is no citation 3, only 3
ValueError: Citeprocx\Document::setNote(): Argument #2 ($note) must be the number of a note
ValueError: Citeprocx\Document::setNote(): Argument #2 ($note) must be the number of a note
Array
(
    [0] => (Doe 2020, p. 4)
    [1] => (“A <script>alert(1)</script> page”)
)
== Errors change nothing
Citeprocx\InvalidException: there is no reference "unknown"
TypeError: Citeprocx\Document::add(): Argument #1 ($citation) must only contain strings and Citeprocx\Cite objects, int given
TypeError: Citeprocx\Document::add(): Argument #1 ($citation) must be of type Citeprocx\Citation|Citeprocx\Cite|array|string, int given
Citeprocx\SyntaxException: expected a value (byte 1)
JsonException: Malformed UTF-8 characters, possibly incorrectly encoded
DomainException: mine
TypeError: Citeprocx\Document::setUncited(): Argument #1 ($ids) must only contain strings, int given
(Doe 2020, p. 4)
Error: The Citeprocx\Document object is already initialized
Citeprocx\InvalidException: none of the locales en-US was given; load their files, which are in the package citation-style-language/locales
TypeError: Citeprocx\Document::__construct(): Argument #2 ($locales) must only contain Citeprocx\Locale objects, string given
ReflectionException: Class Citeprocx\Document is an internal class marked as final that cannot be instantiated without invoking its constructor
Error: Trying to clone an uncloneable object of class Citeprocx\Document
Error: Cannot modify readonly property Citeprocx\Cite::$id
Error: The Citeprocx\Cite object is already initialized
TypeError: Citeprocx\Citation::__construct(): Argument #1 ($cites) must only contain strings and Citeprocx\Cite objects, int given
ValueError: Citeprocx\Versions::__construct(): Argument #2 ($original) must contain the text in front and the one behind
ValueError: the text is not UTF-8
ValueError: the text is not UTF-8
Citeprocx\LimitException: citation "0": more than 1048576 bytes of output
== References of PHP
(Doe 2020)
== Bibliography
doe ok
doe-b ok
mueller ok
tanaka ok
none ok
Citeprocx\LimitException: more than 1 references (byte 172)
array(0) {
}
