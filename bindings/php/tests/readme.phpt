--TEST--
The quick start of the README
--EXTENSIONS--
citeprocx
--FILE--
<?php
require "helper.inc";

preg_match('/^```php\n<\?php\n(.*?)^```/ms', file_get_contents(__DIR__ . "/../README.md"), $code);
$directory = sys_get_temp_dir() . "/citeprocx-" . getmypid();
$csl = "$directory/vendor/citation-style-language";
mkdir("$csl/styles", recursive: true);
mkdir("$csl/locales");
$files = [
    "$directory/vendor/autoload.php" => "<?php\n",
    "$csl/styles/apa.csl" => content("author-date.csl"),
    "$csl/locales/locales-en-US.xml" => content("locales-en-US.xml"),
];
array_map(file_put_contents(...), array_keys($files), $files);
chdir($directory);
(function (string $code): void { eval($code); })($code[1]);
// Windows does not remove the current directory.
chdir(__DIR__);
array_map(unlink(...), array_keys($files));
array_map(rmdir(...), ["$csl/styles", "$csl/locales", $csl, "$directory/vendor", $directory]);
?>
--EXPECT--
Doe, Jane. 2020. <i>On Citations</i>.
0 (Doe 2020, p. 12)
Doe, Jane. 2020. <i>On Citations</i>.
