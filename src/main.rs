use embassy_executor::Executor;

use crate::task_control::{Aborted, TaskControlToken, TaskController};

mod task_control;

/// Macro to easily put something into a static.
#[doc(hidden)]
#[macro_export]
macro_rules! mk_static {
    ($t:ty,$val:expr) => {{
        static STATIC_CELL: static_cell::StaticCell<$t> = static_cell::StaticCell::new();
        #[deny(unused_attributes)]
        let x = STATIC_CELL.uninit().write(($val));
        x
    }};
}

fn main() {
    println!("Starting embassy_sync's Signal test");

    let executor = mk_static!(Executor, Executor::new());
    let task_controller = mk_static!(TaskController<bool, ()>, TaskController::new());

    executor.run(|spawner| {
        spawner.must_spawn(some_task(task_controller.token()));
        spawner.must_spawn(wait_result(task_controller));
    });
}

/// Task that waits for the result of another task
#[embassy_executor::task]
async fn wait_result(controller: &'static TaskController<bool, ()>) {
    match controller.wait_for_result().await {
        Ok(result) => dbg!("Got result {}", result),
        Err(Aborted {}) => panic!("Task aborted"),
    };
}

/// Task that return true after 1000ms
#[embassy_executor::task]
async fn some_task(mut task_control: TaskControlToken<bool, ()>) {
    task_control
        .run_cancellable(|_| async {
            embassy_time::Timer::after_millis(1000).await;
            true
        })
        .await;
}
