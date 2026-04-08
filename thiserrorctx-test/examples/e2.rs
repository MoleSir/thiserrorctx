use std::fs::File;
use thiserrorctx::Context; 

#[thiserrorctx::context_error] 
pub enum MyError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("utf8: {0}")]
    Utf8(#[from] std::str::Utf8Error),

    #[error("Logic error: {0}")]
    Msg(String),
}

#[thiserrorctx::context_error(result = "MyResult2")] 
pub enum MyError2 {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Logic error: {0}")]
    Msg(String),
}


fn do_something() -> MyResult<()> {
    thiserrorctx::ensure!(1==1, MyError::Msg("???".to_string()));
    let _f = File::open("xxx")?;
    // you need choose which error to conver!
    let _f = File::open("not_exists.txt")
        .map_err(MyError::Io)
        .context("Failed to open config file")?;

    let _f = File::open("not_exists.txt")
        .map_err(MyError::Io)
        .context("Failed to open config file")?;

    thiserrorctx::bail!(MyError::Msg("???".to_string()));
}

fn do_logic() -> MyResult<()> {
    MyError::Msg("value is too low".into()).context("hhh");
    Err(MyError::Msg("value is too low".into()))?;
    thiserrorctx::bail!(MyError::Msg("???".to_string()))
}

fn long_context() -> MyResult<()> {
    do_logic()
        .context("context1")
        .context("context2")
        .context("context3")
        .context("context4")
        .context("context5")
}

fn main() {
    match do_something().context("do something") {
        Ok(_) => println!("Success"),
        Err(e) => {
            println!("Error Display:\n{}", e);             
            println!("\nDebug:\n{:?}", e);

        }
    }

    match do_logic().context("do logic") {
        Ok(_) => println!("Success"),
        Err(e) => {
            println!("Error Display:\n{}", e);
        }
    }

    match long_context() {
        Ok(_) => println!("Success"),
        Err(e) => {
            println!("Error Display:\n{}", e);
        }
    }
}