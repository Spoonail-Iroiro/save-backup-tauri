use std::{
    io::{self, stderr, BufWriter, Write},
    sync::Mutex,
    time::Instant,
};

use tempfile::{self, NamedTempFile};
use tracing::{debug, error, instrument, level_filters::LevelFilter, warn};
use tracing_subscriber::{
    fmt::writer::BoxMakeWriter, layer::SubscriberExt, util::SubscriberInitExt, Layer,
};

#[instrument(err)]
fn some_fn_fail() -> Result<(), io::Error> {
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "File already exists",
    ))
}

#[test]
fn test_instrument_logging() {
    let file_log_layer = tracing_subscriber::fmt::layer();

    tracing_subscriber::registry() //
        .with(file_log_layer)
        .init();

    error!("Hello, file logging!");
    let _ = some_fn_fail();
}

#[test]
fn test_file_logging() {
    let mut tempf = tempfile::Builder::new() //
        .append(true)
        .tempfile()
        .unwrap();
    let file = tempf.reopen().unwrap();
    let file_log_layer = tracing_subscriber::fmt::layer() //
        .with_ansi(false) // Plain text
        // .with_writer(Mutex::new(BufWriter::new(file)));
        .with_writer(file);
    // BufWriter improves performance (about x2), but the write delays (ofc) and you better flush() explicitly at the end of th program.
    //   if you can accept that cost, it should be a better option

    tracing_subscriber::registry() //
        .with(file_log_layer)
        .init();

    error!("Hello, file logging!");
    error!("Hello, file logging!");
    error!("Hello, file logging!");

    let written_maybe = std::fs::read_to_string(tempf.path()).unwrap();
    println!("Written: {written_maybe}");
}

#[test]
fn test_layer_level_config() {
    let stdout_layer = tracing_subscriber::fmt::layer() //
        .without_time();

    let stderr_layer = tracing_subscriber::fmt::layer() //
        .with_writer(stderr)
        .with_filter(LevelFilter::WARN);

    tracing_subscriber::registry()
        .with(stdout_layer) //
        .with(stderr_layer)
        .init();

    debug!("Hello, tracing and layers!");
    warn!("Hello, tracing and layers!");
    error!("Hello, tracing and layers!");
}

#[test]
fn test_conditional_layers() {
    let stdout_layer = tracing_subscriber::fmt::layer() //
        .without_time();

    let flg_stderr_layer = false;

    let stderr_layer = if flg_stderr_layer {
        let l = tracing_subscriber::fmt::layer() //
            .with_writer(stderr);
        Some(l)
    } else {
        None
    };
    tracing_subscriber::registry()
        .with(stdout_layer) //
        .with(stderr_layer)
        .init();

    error!("Hello, tracing and layers!");
}

#[test]
fn test_layers2() {
    let stdout_layer = tracing_subscriber::fmt::layer() //
        .without_time();

    let stderr_layer = tracing_subscriber::fmt::layer() //
        .with_writer(stderr);

    tracing_subscriber::registry()
        .with(stdout_layer) //
        .with(stderr_layer)
        .init();

    error!("Hello, tracing and layers!");
}

#[test]
fn test_layers() {
    let fmt_layer = tracing_subscriber::fmt::layer() //
        .without_time();
    tracing_subscriber::registry()
        .with(fmt_layer) //
        .init();

    error!("Hello, tracing and layers!");
}

#[test]
fn test_logging() {
    tracing_subscriber::fmt()
        .without_time() // Omit timestamp
        .init();

    error!("Hello, tracing!");
}

mod toy_bench {
    use super::*;

    fn get_tempfile_no_cleanup() -> NamedTempFile {
        let tempf = tempfile::Builder::new() //
            .append(true)
            .disable_cleanup(true)
            .tempfile()
            .unwrap();

        println!("Temp file this time: {}", tempf.path().display());

        tempf
    }

    // Toy bench for tracing-appender non_blocking
    // #[test]
    // #[ignore = "Toy bench"]
    // fn toy_bench_tracing_appender_logging() {
    //     let tempf = get_tempfile_no_cleanup();
    //     let file = tempf.reopen().unwrap();
    //     let (non_blocking, _guard) = tracing_appender::non_blocking(file);
    //     let file_log_layer = tracing_subscriber::fmt::layer() //
    //         .with_ansi(false)
    //         .with_writer(non_blocking);

    //     tracing_subscriber::registry() //
    //         .with(file_log_layer)
    //         .init();

    //     let sw = Instant::now();
    //     {
    //         for _ in 0..100000 {
    //             error!("Hello, file logging!");
    //         }
    //     }
    //     println!("Elapsed: {:?}", sw.elapsed())
    // }

    #[test]
    #[ignore = "Toy bench"]
    fn toy_bench_bufwriter_logging() {
        let tempf = get_tempfile_no_cleanup();
        let file = tempf.reopen().unwrap();
        let file_log_layer = tracing_subscriber::fmt::layer() //
            .with_ansi(false)
            .with_writer(Mutex::new(BufWriter::with_capacity(512, file)));

        tracing_subscriber::registry() //
            .with(file_log_layer)
            .init();

        {
            let sw = Instant::now();
            for _ in 0..100000 {
                error!("Hello, file logging!");
            }
            println!("Elapsed: {:?}", sw.elapsed())
        }
    }

    #[test]
    #[ignore = "Toy bench"]
    fn toy_bench_raw_file_logging() {
        let tempf = get_tempfile_no_cleanup();
        let file = tempf.reopen().unwrap();
        let file_log_layer = tracing_subscriber::fmt::layer() //
            .with_ansi(false)
            .with_writer(file);

        tracing_subscriber::registry() //
            .with(file_log_layer)
            .init();

        {
            let sw = Instant::now();
            for _ in 0..100000 {
                error!("Hello, file logging!");
            }
            println!("Elapsed: {:?}", sw.elapsed())
        }
    }

    #[test]
    fn test_raw_file_logging() {
        let tempf = get_tempfile_no_cleanup();
        let file = tempf.reopen().unwrap();
        let file_log_layer = tracing_subscriber::fmt::layer() //
            .with_ansi(false)
            .with_writer(file);

        tracing_subscriber::registry() //
            .with(file_log_layer)
            .init();

        error!("Hello, file logging!");
        error!("Hello, file logging!");
        error!("Hello, file logging!");
    }
}
