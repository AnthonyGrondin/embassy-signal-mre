# Embassy-sync Signal MRE

Reproduction of a bug discussed here: https://matrix.to/#/!YoLPkieCYHGzdjUhOK:matrix.org/$6laLkRS7ZzDz69z2vofkKGyu1F-0xnEYzsdIJPRYkmw?via=matrix.org&via=beeper.com&via=tchncs.de

The situation was initially discovered on ESP32S3, but ported over to STD where the behaviour is the same.

## Running:

```
cargo run --release --locked
```

## How to test

Inside of [task_controller](./src/task_control.rs) the method `wait_for_result()` has two sections. One that uses [wait](https://docs.embassy.dev/embassy-sync/git/default/signal/struct.Signal.html#method.wait) and the other that uses [try_take](https://docs.embassy.dev/embassy-sync/git/default/signal/struct.Signal.html#method.try_take) in a busy loop that yields to the executor

When using `wait().await` it doesn't ever return a result, while when using the busy loop, it returns after second and prints the following:

```
Starting embassy_sync's Signal test
[src/main.rs:35:23] "Got result {}" = "Got result {}"
[src/main.rs:35:23] result = true
```
