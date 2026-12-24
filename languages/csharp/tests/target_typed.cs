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
