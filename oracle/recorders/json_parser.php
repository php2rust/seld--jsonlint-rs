<?php
// Records what upstream's JsonParser::parse() and Utf8Validator::validate()
// give for a corpus of inputs, as JSON:
//
//   {"parse": [{"input": hex, "flags": int, "value": hex(serialize($result))}
//              | {"input", "flags", "class", "message": hex, "details": hex(serialize)}
//              (+ "errors": [[level, message], ...] when PHP raised any)],
//    "unicode": [[codepoint, hex(result)], ...]   (\uXXXX escapes whose result is
//                                                  not the code point's UTF-8)
//    "unicode_count": int,
//    "utf8": [{"input": hex, "class"?, "message"?: hex, "details"?: getDetails()}]}
//
// The corpus: the inputs of JsonParserTest, hand-written error cases, and
// inputs made by mutating valid documents (mt_srand seeded, so the corpus is
// the same on every run). Run from the repository root:
//   docker run --rm -v $PWD:/w:ro -w /w php:8.4.27-cli-bookworm \
//     php oracle/recorders/json_parser.php > crates/jsonlint/tests/data/json_parser.json

declare(strict_types=1);

$root = 'upstream/seld/jsonlint';
spl_autoload_register(static function (string $class) use ($root): void {
    if (str_starts_with($class, 'Seld\\JsonLint\\')) {
        require $root . '/src/' . str_replace('\\', '/', $class) . '.php';
    }
});

use Seld\JsonLint\JsonParser;
use Seld\JsonLint\ParsingException;
use Seld\JsonLint\Utf8Validator;
use Seld\JsonLint\InvalidEncodingException;

const FLAGS = [
    0,
    JsonParser::PARSE_TO_ASSOC,
    JsonParser::ALLOW_COMMENTS,
    JsonParser::DETECT_KEY_CONFLICTS,
    JsonParser::DETECT_KEY_CONFLICTS | JsonParser::PARSE_TO_ASSOC,
    JsonParser::ALLOW_DUPLICATE_KEYS,
    JsonParser::ALLOW_DUPLICATE_KEYS | JsonParser::PARSE_TO_ASSOC,
    JsonParser::ALLOW_DUPLICATE_KEYS_TO_ARRAY,
    JsonParser::ALLOW_DUPLICATE_KEYS_TO_ARRAY | JsonParser::PARSE_TO_ASSOC,
    JsonParser::VALIDATE_UTF8_ENCODING,
    JsonParser::ALLOW_COMMENTS | JsonParser::PARSE_TO_ASSOC,
    JsonParser::ALLOW_DUPLICATE_KEYS | JsonParser::ALLOW_DUPLICATE_KEYS_TO_ARRAY,
];

// JsonParserTest::$json.
$valid = [
    '42', '42.3', '0.3', '-42', '-42.3', '-0.3',
    '2e1', '2E1', '-2e1', '-2E1', '2E+2', '2E-2', '-2E+2', '-2E-2',
    'true', 'false', 'null', '""', '[]', '{}', '"string"',
    '["a", "sdfsd"]',
    '{"foo":"bar", "bar":"baz", "":"buz"}',
    '{"":"foo", "_empty_":"bar"}',
    '"\u00c9v\u00e9nement"',
    '"http:\/\/foo.com"',
    '"zo\\\\mg"',
    '{"test":"\u00c9v\u00e9nement"}',
    '["\u00c9v\u00e9nement"]',
    '"foo/bar"',
    '{"test":"http:\/\/foo\\\\zomg"}',
    '["http:\/\/foo\\\\zomg"]',
    '{"":"foo"}',
    '{"a":"b", "b":"c"}',
    '0',
    '""',
    '"\u0022"',
    '"Argument \u0022input\u0022 has an invalid value: ..."',
    '"👻"',
    '"\u1f47d"',
];

// More valid documents, and the test's other inputs.
$more = [
    "{\n    \"foo\":\"bar\",\n}",
    "\f{}", "{}\x0b", "[1,\f2]",
    "{\n    \"foo\": 'bar',\n}",
    "{\n    \"foo\": \"bar\\z\",\n}",
    "{\n    \"#3026386-26 - Drush fatal error after upgrading to 8.6.6, 8.5.9, or 7.62: PHP Fatal error: Uncaught TYPO3\\PharStreamWrapper\\Exception\": \"https://www.drupal.org/files/issues/2019-01-16/d8-3026386-26.patch\"\n}",
    "{\n    \"#3026386-26 - Drush fatal error after upgrading to 8.6.6, 8.5.9, or 7.62: PHP Fatal error\": \"https://www.drupal.org/files/issues/201\\9-01-16/d8-3026386-26.patch\n}",
    '{"bar": "foo}', "{\"bar\": \"foo\nbar\"}", "\n\n", 'ABCD',
    '{"a":"b", "a":"c"}', '{"":"b", "_empty_":"a"}', '{"a":"b", "a":"c", "a":"d"}',
    '{"":"a", "_empty_":"b"}', '{"one":"a", "two":{"three": "four"}, "": "empty"}',
    "\"abcd\xc3\xa9\"", "\"abcd\xe9\"", "\xEF\xBB\xBF{}", '{"', '["a", "sdfsd"]//test',
    '[/*"a",*/ "sdfsd"]//', '["a", "sdf//sd"]/**/', '/**/{/*"":*/"g":"foo"}', '{"a":"b"}//, "b":"c"}',
    file_get_contents($root . '/tests/with-comments.json'),
    file_get_contents($root . '/tests/without-comments.json'),
    file_get_contents($root . '/tests/bom.json'),
    file_get_contents($root . '/tests/validutf8.json'),
    file_get_contents($root . '/tests/nonvalidutf8.json'),
    '{"a":1,"a":2,"a":3,"a.1":4}', '{"1":1,"1":2}', '{"0":"x","1":"y"}', '{"a":null,"a":1}',
    '{"a":{"__duplicates__":[1]},"a":2}', '{"a":{"__duplicates__":"s"},"a":2}',
    '{"a":{"__duplicates__":false},"a":2}', '{"a":{"__duplicates__":true},"a":2}',
    '{"a":{"__duplicates__":1.5},"a":2}', '{"a":{"__duplicates__":{}},"a":2}',
    '{"a":{"__duplicates__":null},"a":2}', '{"a":["x"],"a":2}', '{"a":{"b":1},"a":{"c":2}}',
    '{"a":"x","a":"y","a.1":"z"}', '{"a":[1,2],"a":[3]}',
    '12345678901234567890', '-12345678901234567890', '1e400', '-1e400', '1.5e-400', '0.1', '1E2',
    '01', '-', '-0', '-0.0', '1.', '.5', '1e', '1e+', '2e2x', '1.2.3', '+1', '0x10', '1 2',
    'tru', 'truex', 'nul', 'falsey', 'True', '[true,false,null]', '[1,]', '[,1]', '{,}', '{"a"}',
    '{"a":}', '{"a" 1}', '{a:1}', '{"a":1,,"b":2}', '[1 2]', '[[[]]]', '{"a":[{"b":{}}]}',
    '"\t"', "\"a\x01b\"", '"\x"', '"\u12"', '"\u12G4"', '"\\', '"\\"', '"abc\\"', '"a\\"b"',
    '"\u0001\u001f"', '"\u007f\u0080\u009f"', '"\u00e9\u07ff\u0800\uffff"', '"a\ud834\udd1eb"',
    '"\ud800\udc00\udbff\udfff"', '"\\\\ud83d\\\\ude00"', '"\\\\\ud83d\ude00"',
    '"\ud83d\ud83d\ude00"', '"\ude00\ud83d"', '"\uD83D\uDE00"', '"\ud83dx\ude00"', '"\ud83d\n"', '"\ud83d\u0041"',
    '{"\u0000a": 1}', '{"\u0000": 1}', '{"a": 1, "\u0000b": 2}', '{"\u0000a": 1, "b\u0000": 2}', '{"a\u0000b": 1}',
    "{\"a\": 1,\n \"\\u0000b\":\n 2}",
    '9223372036854775807', '9223372036854775808', '-9223372036854775808', '-9223372036854775809', '-1',
    '1000000000000000000000000000000', '{"id": 18446744073709551615, "ids": [9223372036854775807, 9223372036854775808]}',
    '"\ud83d\ude00"', '"\u0000"', '"\u0041"', '"\u00e9\u00E9"', '"\uFFFF"', '"\uD800"',
    "[\"a\",\n\"b\" \"c\"]", "{\n\"a\": 1\n\"b\": 2}", "[\r\n1,\r\n2\r\n,]", "\n\n\n[1,\n2,\n3,]",
    '// only a comment', '/* open', '*/', '[1 */]', '{"a": /* c */ 1}', "[1, // c\n 2]",
    "// c\n[1]", "/* a */ /* b */ 3", '[1]/*', '[1]//', "{\"a\":\n'b'}", "'single'",
    "[\"unterminated\n", '["a" , ]', "{\"key\": \"value\",\n \"other\": tru}",
    str_repeat('[', 30) . str_repeat(']', 29), '{"a":' . str_repeat(' ', 40) . '}',
    '"' . str_repeat('x', 50) . '\q' . str_repeat('y', 10) . '"',
    "{\"looooooooooooooooooooooooooong\": \"value\", \"x\" ,}", '', ' ', "\t\n", '[1]   ', '   [1]',
    "[1]\n", "\n[1]", "[1]\r\n", '{"a":"\u00e9", "b":"\/"}', "\"\xff\"", "[\"\xc3\"]",
    "\"\xed\xa0\x80\"", "\"\xf4\x90\x80\x80\"", "\"\xe0\x80\x80\"", '[1e5, 1E-5, -0e0, 0.0e+0]',
    '{"a" : "b" , "c" : [ 1 , 2 ] }', '{"\u0061":1,"a":2}', '[1]x', 'null null', '{}{}',
];

$documents = array_merge($valid, $more);
$out = ['parse' => [], 'unicode' => [], 'unicode_count' => 0, 'utf8' => []];

function record(string $input, int $flags): array
{
    $errors = [];
    set_error_handler(static function (int $level, string $message) use (&$errors): bool {
        $errors[] = [$level, $message];
        return true;
    });
    $row = ['input' => bin2hex($input), 'flags' => $flags];
    try {
        $value = (new JsonParser())->parse($input, $flags);
        $row['value'] = bin2hex(serialize($value));
    } catch (\Throwable $e) {
        $row['class'] = get_class($e);
        $row['message'] = bin2hex($e->getMessage());
        if ($e instanceof ParsingException) {
            $row['details'] = bin2hex(serialize($e->getDetails()));
        }
    } finally {
        restore_error_handler();
    }
    if ($errors) {
        $row['errors'] = $errors;
    }
    return $row;
}

foreach ($documents as $input) {
    foreach (FLAGS as $flags) {
        $out['parse'][] = record($input, $flags);
    }
}

// Mutations of the documents: delete, insert or replace one or two bytes.
mt_srand(20261217);
$alphabet = "{}[],:\"'\\/*-+.0123456789eEtrufalsn \t\n\r\x0b\x0cabxyz\xc3\xa9\xff";
for ($i = 0; $i < 4000; $i++) {
    $input = $documents[mt_rand(0, count($documents) - 1)];
    $edits = mt_rand(1, 2);
    for ($e = 0; $e < $edits; $e++) {
        $at = mt_rand(0, strlen($input));
        $byte = $alphabet[mt_rand(0, strlen($alphabet) - 1)];
        switch (mt_rand(0, 2)) {
            case 0: $input = substr($input, 0, $at) . substr($input, $at + 1); break;
            case 1: $input = substr($input, 0, $at) . $byte . substr($input, $at); break;
            default: $input = substr($input, 0, $at) . $byte . substr($input, $at + 1);
        }
    }
    $out['parse'][] = record($input, FLAGS[mt_rand(0, count(FLAGS) - 1)]);
}

// \uXXXX escapes: only those whose value is not the code point's UTF-8.
$parser = new JsonParser();
for ($cp = 0; $cp <= 0xFFFF; $cp++) {
    $value = $parser->parse(sprintf('"\u%04X"', $cp));
    $out['unicode_count']++;
    if ($value !== mb_chr($cp, 'UTF-8')) {
        $out['unicode'][] = [$cp, bin2hex($value)];
    }
}

// Utf8Validator::validate() on random bytes.
$octets = array_merge(range(0x20, 0x7e), [0x0a, 0x0a], range(0x80, 0xff), range(0x80, 0xbf));
$utf8 = ["", "abc\xc3\xa9", "line 1\nline 2\n\xff", "\xe2\x82", "\xf0\x9f\x98", "\xed\xa0\x80", "a\n\xc3\n"];
for ($i = 0; $i < 3000; $i++) {
    $s = '';
    for ($n = mt_rand(0, 10); $n > 0; $n--) {
        $s .= chr($octets[mt_rand(0, count($octets) - 1)]);
    }
    $utf8[] = $s;
}
foreach ($utf8 as $input) {
    $row = ['input' => bin2hex($input)];
    try {
        Utf8Validator::validate($input);
    } catch (InvalidEncodingException $e) {
        $row['class'] = get_class($e);
        $row['message'] = bin2hex($e->getMessage());
        $row['details'] = $e->getDetails();
    }
    $out['utf8'][] = $row;
}

echo json_encode($out, JSON_UNESCAPED_SLASHES | JSON_THROW_ON_ERROR), "\n";
