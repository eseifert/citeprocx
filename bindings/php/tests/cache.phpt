--TEST--
Old styles leave the cache, but can still be used
--EXTENSIONS--
citeprocx
--INI--
citeprocx.cache_size=20K
citeprocx.references=2
--FILE--
<?php
require "helper.inc";

use Citeprocx\{Document, Locale, Style};

$xml = content("author-date.csl");
$locale = Locale::parse(content("locales-en-US.xml"));
$styles = [];
for ($i = 0; $i < 200; $i++) {
    $styles[] = Style::parse(str_replace("</style>", "<!-- $i --></style>", $xml));
}
foreach ($styles as $style) {
    $document = new Document($style, [$locale]);
    $document->addReferences([["id" => "a", "type" => "book", "title" => "T"]]);
    $document[] = "a";
    $document->update();
}
echo $document[0], "\n";

// The configuration also has limits.
$references = array_map(fn ($id) => ["id" => "$id", "type" => "book", "title" => "T"], range(1, 3));
fails(fn () => (new Document($style, [$locale]))->addReferences($references));
(new Document($style, [$locale], limits: ["references" => 3]))->addReferences($references);
var_dump(ini_set("citeprocx.references", "-1"), ini_set("citeprocx.references", "3"));
(new Document($style, [$locale]))->addReferences($references);
?>
--EXPECT--
(“T”)
Citeprocx\LimitException: more than 2 references (byte 75)
bool(false)
string(1) "2"
