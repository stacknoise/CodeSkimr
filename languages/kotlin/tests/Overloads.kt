package shop

class CartService {
    fun add(product: String) {
        add(product, 1)
    }

    fun add(product: String, quantity: Int) {}
}

class CartServiceTest {
    fun addsOne(service: CartService) {
        service.add("tea")
    }

    fun addsMany(service: CartService) {
        service.add("tea", 3)
    }
}
