--TEST--
Styles and locales
--EXTENSIONS--
citeprocx
--FILE--
<?php
require "helper.inc";

use Citeprocx\{Locale, Style};

$style = Style::fromFile(CASES . "/files/author-date.csl");
var_dump($style->id() !== "", $style->title(), $style->parent(), $style->usesNotes(), $style->hasBibliography());
var_dump($style->warnings() === [], $style->locales("de-AT"));
$numeric = content("numeric.csl");
$other = str_replace('"flush"', '"margin" entry-spacing="0" line-spacing="2"', $numeric);
foreach ([$style, Style::parse($numeric), Style::parse($other)] as $s) {
    echo json_encode([$s->hangingIndent(), $s->entrySpacing(), $s->lineSpacing(), $s->secondFieldAlign()]), "\n";
}
$dependent = Style::parse(content("dependent.csl"));
var_dump($dependent->parent() !== null, $dependent->warnings());
var_dump(Locale::parse(content("locales-de-DE.xml"))->lang());

fails(fn () => Style::parse("<style"));
fails(fn () => Style::parse("<style/>"));
fails(fn () => Locale::parse(content("locales-de-DE.xml"), ["xml_bytes" => 10]));
fails(fn () => Style::parse("", ["bytes" => 10]));
fails(fn () => Style::parse("", ["xml_bytes" => -1]));
fails(fn () => Style::parse("", ["xml_bytes" => "10"]));
fails(fn () => Style::parse("", [10]));
fails(fn () => $style->withModules(["us"]));
echo implode(" ", $style->locales("../de")), "\n";
fails(fn () => clone $style);
fails(fn () => serialize($style));
fails(fn () => $style->name = "");
fails(fn () => (new ReflectionClass(Style::class))->newInstance());
try {
    Style::parse("<style");
} catch (Citeprocx\SyntaxException $error) {
    var_dump($error instanceof RuntimeException, is_int($error->offset));
}
fails(fn () => Style::fromFile("/does/not/exist"));
fails(fn () => Style::fromFile("a\0b"));
?>
--EXPECTF--
bool(true)
string(%d) "%s"
NULL
bool(false)
bool(true)
bool(true)
array(3) {
  [0]=>
  string(5) "de-AT"
  [1]=>
  string(5) "de-DE"
  [2]=>
  string(5) "en-US"
}
[true,1,1,null]
[false,1,1,"flush"]
[false,0,2,"margin"]
bool(true)
array(0) {
}
string(5) "de-DE"
Citeprocx\SyntaxException: %s (byte %d)
Citeprocx\InvalidException: %s
Citeprocx\LimitException: %s
ValueError: Citeprocx\Style::parse(): Argument #2 ($limits) contains an unknown limit "bytes"
ValueError: Citeprocx\Style::parse(): Argument #2 ($limits) must contain natural numbers, but not for "xml_bytes"
ValueError: Citeprocx\Style::parse(): Argument #2 ($limits) must contain natural numbers, but not for "xml_bytes"
ValueError: Citeprocx\Style::parse(): Argument #2 ($limits) contains an unknown limit ""
ValueError: Citeprocx\Style::withModules(): Argument #1 ($modules) must contain strings with the names of modules as keys
%s
Error: Trying to clone an uncloneable object of class Citeprocx\Style
Exception: Serialization of 'Citeprocx\Style' is not allowed
Error: Cannot create dynamic property Citeprocx\Style::$name
ReflectionException: Access to non-public constructor of class Citeprocx\Style
bool(true)
bool(true)
RuntimeException: Citeprocx\Style::fromFile(%S): Failed to open stream: No such file or directory
ValueError: Citeprocx\Style::fromFile(): Argument #1 ($path) must not contain any null bytes
