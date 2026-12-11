package metrics

type T struct{}

func plain() int { return 1 }

func branches(a, b int) int {
	if a > 0 && b > 0 {
		return 1
	} else if a < 0 || b < 0 {
		return 2
	}
	return 0
}

func loops(xs []int, n int) int {
	for {
		break
	}
	for n > 0 {
		n--
	}
	for i := 0; i < n; i++ {
	}
	for range xs {
	}
	return n
}

func cases(x int, v interface{}, c chan int) {
	switch x {
	case 1, 2:
	case 3:
	default:
	}
	switch v.(type) {
	case int:
	default:
	}
	select {
	case <-c:
	default:
	}
}

func outer() func() int {
	return func() int {
		if true {
			return 1
		}
		return 0
	}
}

func params(a, b int, c string, rest ...int) {}

func unnamed(int, string) {}

func (t T) method(x int) {}

func literals() {
	_ = 0
	_ = 1
	_ = 42
	_ = 2.5
	_ = 0.0
	_ = "x"
	_ = ""
	_ = 'y'
	const limit = 99
	_ = limit
}
