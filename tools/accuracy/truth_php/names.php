<?php
// Independent list of the declarations of a PHP corpus (ADR 0210), made with nikic/php-parser and
// not with Tree-sitter. Usage: php names.php ROOT [SKIPPED_FOLDER...]
// One JSON object per line: kind, file (relative to ROOT, `/` as separator), line, name. The kinds
// are those of the symbols of the pack: namespace, class, interface, trait, enum, function, method,
// constructor, property, constant, enum_member. Anonymous classes, closures, parameters and local
// variables are no declarations of the code that the pack lists.

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use PhpParser\Node;
use PhpParser\Node\Stmt;
use PhpParser\NodeTraverser;
use PhpParser\NodeVisitorAbstract;
use PhpParser\ParserFactory;

const CONSTRUCTOR = '__construct';

/** Collects the declarations of one file. */
final class Collector extends NodeVisitorAbstract
{
    /** @var list<array{string,int,string}> */
    public array $found = [];

    public function enterNode(Node $node)
    {
        $line = $node->getStartLine();
        if ($node instanceof Stmt\Namespace_ && $node->name !== null) {
            $this->add('namespace', $line, $node->name->toString());
        } elseif ($node instanceof Stmt\Class_ && $node->name !== null) {
            $this->add('class', $line, $node->name->toString());
        } elseif ($node instanceof Stmt\Interface_) {
            $this->add('interface', $line, $node->name->toString());
        } elseif ($node instanceof Stmt\Trait_) {
            $this->add('trait', $line, $node->name->toString());
        } elseif ($node instanceof Stmt\Enum_) {
            $this->add('enum', $line, $node->name->toString());
        } elseif ($node instanceof Stmt\Function_) {
            $this->add('function', $line, $node->name->toString());
        } elseif ($node instanceof Stmt\ClassMethod) {
            $name = $node->name->toString();
            $this->add(strtolower($name) === CONSTRUCTOR ? 'constructor' : 'method', $line, $name);
            if (strtolower($name) === CONSTRUCTOR) {
                foreach ($node->params as $param) {
                    if ($param->flags !== 0 && $param->var instanceof Node\Expr\Variable && is_string($param->var->name)) {
                        $this->add('property', $param->getStartLine(), $param->var->name);
                    }
                }
            }
        } elseif ($node instanceof Stmt\Property) {
            foreach ($node->props as $prop) {
                $this->add('property', $prop->getStartLine(), $prop->name->toString());
            }
        } elseif ($node instanceof Stmt\ClassConst || $node instanceof Stmt\Const_) {
            foreach ($node->consts as $const) {
                $this->add('constant', $const->getStartLine(), $const->name->toString());
            }
        } elseif ($node instanceof Stmt\EnumCase) {
            $this->add('enum_member', $line, $node->name->toString());
        }
        return null;
    }

    private function add(string $kind, int $line, string $name): void
    {
        $this->found[] = [$kind, $line, $name];
    }
}

/** @return list<string> */
function sources(string $root, array $skip): array
{
    $files = [];
    $walk = function (string $folder) use (&$walk, &$files, $skip): void {
        $entries = scandir($folder);
        sort($entries);
        foreach ($entries as $entry) {
            if ($entry === '.' || $entry === '..' || $entry === '.git') {
                continue;
            }
            $path = $folder . '/' . $entry;
            if (is_dir($path)) {
                if (!in_array($entry, $skip, true)) {
                    $walk($path);
                }
            } elseif (str_ends_with($entry, '.php')) {
                $files[] = $path;
            }
        }
    };
    $walk($root);
    return $files;
}

$root = rtrim(realpath($argv[1] ?? '.'), '/');
$skip = array_slice($argv, 2);
$parser = (new ParserFactory())->createForNewestSupportedVersion();
foreach (sources($root, $skip) as $path) {
    $collector = new Collector();
    $traverser = new NodeTraverser($collector);
    try {
        $traverser->traverse($parser->parse(file_get_contents($path)) ?? []);
    } catch (PhpParser\Error $error) {
        fwrite(STDERR, "syntax error in $path: " . $error->getMessage() . "\n");
        continue;
    }
    $relative = substr($path, strlen($root) + 1);
    foreach ($collector->found as [$kind, $line, $name]) {
        echo json_encode(['kind' => $kind, 'file' => $relative, 'line' => $line, 'name' => $name]), "\n";
    }
}
