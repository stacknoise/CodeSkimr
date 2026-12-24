namespace Shop.Pages
{
    public class OrderModel { public string Title { get; set; } public bool CanEdit { get; set; } }
    public class ListModel { public string Title { get; set; } }

    public class App { }

    public partial class OrderPage
    {
        public OrderModel Model { get; set; }
    }

    public partial class ListPage
    {
        public ListModel Model { get; set; }
    }
}
