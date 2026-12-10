//! Tests of the engine adapter against a real engine. They need a local engine and an image that
//! holds `sh` and `ls`, so they are ignored; run them with `--ignored` and set
//! `CODESKIMR_TEST_IMAGE` to the image.

#[cfg(test)]
mod cases;
#[cfg(test)]
mod egress;
