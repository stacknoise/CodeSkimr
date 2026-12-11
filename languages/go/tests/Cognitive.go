package cognitive

func straight() {}

func nested(a, b bool) {
	if a {
		for {
			if b {
			}
		}
	}
}

func chain(a, b bool) {
	if a {
	} else if b {
	} else {
	}
}

func runs(a, b, c, d bool) bool {
	return a && b && c || d
}

func branches(x int) {
	switch x {
	case 1:
	case 2:
	}
}

func labelled(xs []int) {
outer:
	for range xs {
		for range xs {
			if len(xs) > 0 {
				continue outer
			}
		}
	}
}

func callbacks(x bool) {
	f := func() {
		if x {
		}
	}
	f()
}
