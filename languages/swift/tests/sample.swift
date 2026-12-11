import Foundation

/// A counter that counts.
public final class Counter: Equatable, CustomStringConvertible {
    public static let shared = Counter()
    private let step: Int = 1
    let id: Int
    var count = 0
    private(set) var total = 0
    public var description: String { "\(count)" }
    var doubled: Int {
        get { count * 2 }
        set { count = newValue / 2 }
    }
    var watched = 0 {
        didSet { total += 1 }
    }

    public init() { id = 0 }

    public convenience init(start: Int) {
        self.init()
        count = start
    }

    deinit {}

    @discardableResult
    public func inc(by n: Int = 1) -> Int {
        if n > 0 && count < 10 || n < 0 {
            count += n
        }
        for i in 0..<n {
            _ = i
        }
        while count > 100 {
            count -= 1
        }
        switch n {
        case 1:
            break
        case 2, 3:
            break
        default:
            break
        }
        guard let x = Optional(n) else { return 0 }
        let y = x > 1 ? 1 : 2
        helper(y)
        return count
    }

    subscript(i: Int) -> Int { i }

    static func == (a: Counter, b: Counter) -> Bool { a.count == b.count }

    class func make() -> Counter { Counter() }

    typealias Alias = Int

    enum Kind {
        case a, b(Int)
        case c
    }
}

struct Point<T> {
    var x: T
    var y: T
    fileprivate func f() {}
}

enum Dir: String {
    case north = "n", south
    func opp() -> Dir { .south }
}

protocol Shape: AnyObject {
    var area: Double { get }
    func draw()
    init(side: Int)
    associatedtype Elem
    static func make() -> Self
}

extension Counter: Sendable {
    func twice() {
        inc()
        inc()
    }
}

extension Array where Element == Int {
    var sum: Int { reduce(0, +) }
}

extension Outer.Inner {
    func deep() {}
}

actor Bank {
    func f() async {}
}

func helper(_ v: Int) {
    print(v)
    Counter.shared.inc(by: v)
    let c = Counter(start: 1)
    _ = c
    func local() {}
}

let globalConst = 5
var globalVar = 6
var computedGlobal: Int { 7 }

open class Base {
    open func over() {}
    internal func inner() {}
    package var pkg = 1
}

typealias Top = [String: Int]
