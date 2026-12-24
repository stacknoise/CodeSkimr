using System.Collections.Generic;

namespace Shop.Targets;

public record Notice(string Name, string Text);
public record Label(string Name, string Text);
public class Entry { public string Id { get; set; } }
public class Other { public string Id { get; set; } }
public class Basket { public Entry Entry { get; set; } }
public class Crate { public Entry Entry { get; set; } }

public class Maker
{
    public Notice FromBody(string v) => new(Name: v, Text: "a");
    public Notice FromReturn(string v) { return new(Name: v, Text: "b"); }
    public List<Notice> FromList(string v) => [new(Name: v, Text: "c")];
    public Notice[] FromArray(string v) => [new(Name: v, Text: "d")];
    public Notice Field = new(Name: "e", Text: "f");
    public Notice Property => new(Name: "g", Text: "h");
    public void Local() { Notice n = new(Name: "i", Text: "j"); Notice[] all = [new(Name: "k", Text: "l")]; }
    public string Chain(Basket basket, Crate crate) => basket.Entry.Id + crate.Entry.Id;
}

public class Box<T> { public T Value { get; set; } public T Get<T2>() => default; public T2 Pick<T2>() => default; }
public class Item { public string Id { get; set; } }
public class Wrapped { public Box<Item> Box { get; set; } public string Read() => Box.Value.Id; public string Choose(Box<Item> b) => b.Pick<Item>().Id; }

public class Asyncs
{
    public async System.Threading.Tasks.Task<Notice> Plain(string v) { return new(Name: v, Text: "m"); }
    public async Task<Notice> Waits(string v) { await Task.Delay(1); return new(Name: v, Text: "n"); }
    public async Task<Notice> Arrow(string v) => new(Name: v, Text: "o");
}
