--TEST--
The cases that all packages have in common
--EXTENSIONS--
citeprocx
--FILE--
<?php
require "helper.inc";

use Citeprocx\{Authors, Citation, Cite, Document, Format, Languages, Locale, Style, Version, Versions};

function style(array $case, array $limits): Style
{
    $style = Style::parse(content($case["style"]), $limits);
    $names = $style->modules(json_decode(content($case["references"]), true), $case["lang"] ?? null);
    $files = array_intersect_key($case["modules"] ?? [], array_flip($names));
    return $style->withModules(array_map(content(...), $files), $limits);
}

function locales(array $case): array
{
    return array_map(fn ($name) => Locale::parse(content($name)), $case["locales"]);
}

function cite(array|string $value): Cite|string
{
    if (isset($value["authors"])) {
        $value["authors"] = Authors::from($value["authors"]);
    }
    return is_array($value) ? new Cite(...$value) : $value;
}

function citation(array|string $value): Citation|Cite|array|string
{
    if (is_array($value) && isset($value["cites"])) {
        return new Citation(array_map(cite(...), $value["cites"]), $value["note"] ?? 0);
    }
    return is_array($value) && array_is_list($value) ? array_map(cite(...), $value) : cite($value);
}

function languages(array $value): Languages
{
    foreach ($value as &$part) {
        if (!array_is_list($part)) {
            if (isset($part["main"])) {
                $part["main"] = Version::from($part["main"]);
            }
            $part = new Versions(...$part);
        }
    }
    return new Languages(...$value);
}

function error(Citeprocx\Exception $error): array
{
    preg_match('/(\w+)Exception$/', get_class($error), $kind);
    return ["error" => strtolower($kind[1])];
}

function pairs(array $texts): array
{
    return array_map(null, array_keys($texts), $texts);
}

function act(Document $document, array $step, array $case, array $limits): ?array
{
    $citation = isset($step["citation"]) ? citation($step["citation"]) : null;
    try {
        switch ($step["do"]) {
            case "add_references": $document->addReferences($step["references"]); break;
            case "remove_reference": $document->removeReference($step["id"]); break;
            case "set_uncited": $document->setUncited($step["ids"]); break;
            case "append": $document->add($citation); break;
            case "insert": $document->insert($step["index"], $citation); break;
            case "replace": $document->replace($step["index"], $citation); break;
            case "remove": $document->remove($step["index"]); break;
            case "move": $document->move($step["from"], $step["to"]); break;
            case "set_note": $document->setNote($step["index"], $step["note"]); break;
            case "set_style":
                $step["references"] = $case["references"];
                $document->setStyle(style($step, $limits), locales($step), $step["lang"] ?? null);
                break;
            case "render": return ["text" => $document->render($citation)];
            case "render_each":
                return ["each" => array_map(
                    fn ($item) => $item instanceof Citeprocx\Exception
                        ? error($item)
                        : [$item->citation, $item->text, $item->label],
                    $document->renderEach($step["references"]),
                )];
            case "update":
                $changes = $document->update();
                return [
                    "citations" => pairs($changes->citations),
                    "entries" => pairs($changes->entries),
                    "order" => $changes->order,
                ];
            default: throw new Error("unknown step $step[do]");
        }
    } catch (Citeprocx\Exception $error) {
        return error($error);
    }
    return null;
}

function same(string $what, mixed $expected, mixed $actual): void
{
    // The order of keys does not matter, but that of lists does.
    if ($expected != $actual || json_encode($expected) !== json_encode($actual)) {
        echo "$what:\n  ", json_encode($expected), "\n  ", json_encode($actual), "\n";
    }
}

$files = glob(CASES . "/*.json");
foreach ($files as $path) {
    $name = basename($path, ".json");
    $case = json_decode(file_get_contents($path), true, flags: JSON_THROW_ON_ERROR);
    $limits = $case["limits"] ?? [];
    $format = Format::from($case["format"] ?? "html");
    $document = new Document(style($case, $limits), locales($case), $case["lang"] ?? null, $format, $limits, $case["links"] ?? false);
    $document->addReferences(content($case["references"]));
    if (isset($case["languages"])) {
        $document->setLanguages(languages($case["languages"]));
    }
    if (isset($case["abbreviations"])) {
        $document->setAbbreviations($case["abbreviations"]);
    }
    foreach ($case["steps"] ?? [] as $number => $step) {
        same("$name, step $number", $step["expect"] ?? null, act($document, $step, $case, $limits));
    }
    $entries = $document->bibliography();
    same("$name, citations", $case["citations"], $document->citations());
    same("$name, bibliography", $case["bibliography"], array_map(fn ($entry) => [$entry->id, $entry->text, $entry->label], $entries));
    if (isset($case["runs"])) {
        $texts = [...$document->citations(), ...array_column($entries, "text")];
        same("$name, runs", $case["runs"], array_map(fn ($text) => array_map(
            fn ($run) => [$run->text, array_column($run->looks, "value"), $run->link],
            Citeprocx\parse_runs($text),
        ), $texts));
    }
}
echo count($files) > 10 ? "done\n" : "cases are missing\n";
?>
--EXPECT--
done
