import 'package:flutter/material.dart';

typedef Callback = void Function(int);
typedef void LegacyCallback(int x);

const int maxItems = 10;
final defaultName = 'x';
int _counter = 0;

/// A counter that can be shown as a widget.
abstract class Counter<T> extends Base with Mixin implements Other {
  static const int limit = 5;
  final int _count;
  String name = 'x';
  static int created = 0;

  Counter(this._count);
  const Counter.zero() : _count = 0;
  Counter._internal(int c) : _count = c;
  factory Counter.make() => Counter(1);

  int get count => _count;
  set count(int v) {}

  void inc() {
    if (_count > 1 && name.isNotEmpty) {
      for (var i = 0; i < 3; i++) {}
    }
  }

  static int twice(int x) => x * 2;
  bool operator ==(Object other) => true;
  void _hidden();
}

mixin Walker on Animal {
  void walk() {}
}

enum Color {
  red,
  green;

  void paint() {}
}

extension StringX on String {
  int get len => length;
}

extension type Id(int value) {
  int twice() => value * 2;
}

class Pair<A> = Object with Mixin;

class MyApp extends StatelessWidget {
  @override
  Widget build(BuildContext context) {
    try {
      return Text(name ?? 'none');
    } catch (e) {
      return const SizedBox();
    }
  }
}

String describe(int x) {
  switch (x) {
    case 1:
      return 'one';
    default:
      return x > 1 || x < 0 ? 'many' : 'none';
  }
}

void main() {
  var c = Counter.make();
  c.inc();
  print(Counter.twice(2));
  var o = new Counter(1);
}
