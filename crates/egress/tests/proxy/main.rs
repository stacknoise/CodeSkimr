//! Tests of the egress proxy against stand-ins: a resolver that answers what the test says, and a
//! connector that records the address it was asked for and connects to a local echo server.

#[cfg(test)]
mod cases;
