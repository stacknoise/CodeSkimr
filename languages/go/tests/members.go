// Package shop holds orders.
package shop

import "fmt"

// Base is embedded.
type Base struct {
	// ID is the key.
	ID int
	name string // the name
	X, Y float64
}

// Named says its name.
type Named interface {
	fmt.Stringer
	// Name returns the name.
	Name() string
	price(n int) float64
}

// Item is a thing.
type Item struct {
	Base
	*Other
	Named
	Tags []Base
}

type (
	// Alias is a group member.
	Alias = Base
	local int
)

const (
	// Limit is the maximum.
	Limit = 10
	a, b  = 1, 2
)

// Name returns the item name.
func (i *Item) Name() string {
	var base Base = i.Base
	base.ID++
	i.name = fmt.Sprint(Limit, base.ID)
	return i.name
}

func helper[T any](x T) T { return x }

const (
	First, Second = iota, iota + 1
	Third
)
