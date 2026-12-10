<?php
namespace App\Model;

use App\Contracts\Priced;
use App\Contracts\{Named, Sized as Measured};
use function App\helper;
use const App\LIMIT;

const TOP = 1;

/**
 * An order.
 *
 * @deprecated use Basket
 */
#[Entity]
final class Order extends Base implements Priced, Named {
    use Loggable;

    public const MAX = 5, MIN = 1;
    private const HIDDEN = 'x';

    /** The id. */
    private int $id;
    public static ?string $label = null, $other = 'a';
    protected readonly array $items;
    var $legacy;

    public function __construct(private int $a, public readonly string $b = '') {
        $this->id = $a;
        $this->items[] = Order::MAX;
    }

    /** Total. */
    public static function total(Order $o): ?Priced {
        if ($o instanceof Priced && $o->id > 0) {
            return new Order(1);
        }
        return Base::make()->id();
    }

    abstract protected function hidden();
    function plain() { return $this?->id; }
}

enum Kind: string {
    case A = 'a';
    case B = 'b';
    const DEFAULT = self::A;
}

interface Priced extends \Countable { const RATE = 2; public function price(): int; }
trait Loggable { public function log() { require __DIR__ . '/x.php'; include 'y.php'; } }
