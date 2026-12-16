// Package shop holds callables that report what they return (ADR 0231).
package shop

// Flags are the flags of a command.
type Flags struct{}

// Has says whether a flag is set.
func (f *Flags) Has() bool { return true }

// Other has a method of the same name.
type Other struct{}

// Has says no.
func (o *Other) Has() bool { return false }

// Cmd is a command.
type Cmd struct{}

// Flags returns the flags of the command.
func (c *Cmd) Flags() *Flags { return nil }

// NewCmd makes a command.
func NewCmd() *Cmd { return nil }

// Make has two results: no single type.
func Make() (*Cmd, error) { return nil, nil }

// Load returns a slice: no single type.
func Load() []Cmd { return nil }

// Use calls through results.
func Use(c *Cmd) {
	c.Flags().Has()
	x := NewCmd()
	x.Flags()
	y, _ := Make()
	y.Flags()
}

// Parent returns the command that owns the flags.
func (f *Flags) Parent() *Cmd { return nil }

// UseChain calls through a chain of results (ADR 0240).
func UseChain(c *Cmd) {
	c.Flags().Parent().Flags()
}
