use std::fs::File;
use thiserrorctx::Context; 

#[thiserrorctx::Error] 
pub enum MyError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Logic error: {0}")]
    Msg(String),
}

fn do_something() -> MyResult<()> {
    let _f = File::open("xxx")?;
    let _f = File::open("not_exists.txt").context("Failed to open config file")?;
    
    Ok(())
}

fn do_logic() -> MyResult<()> {
    Err(MyError::Msg("value is too low".into()))?;
    Ok(())
}

#[allow(unused)]
fn do_do_logic() -> MyResult<()> {
    let r = do_logic().context("do logic")?;
    Ok(())
}

fn main() {
    println!("--- Test 1: IO ---");
    match do_something() {
        Ok(_) => println!("Success"),
        Err(e) => {
            // 这里 e 是 MyErrorCtx
            println!("Error Display:\n{}", e); 
            // 输出应该是: Failed to open config file: IO error: No such file or directory
            
            println!("\nDebug:\n{:?}", e);
        }
    }

    println!("\n--- Test 2: Logic ---");
    match do_logic() {
        Ok(_) => println!("Success"),
        Err(e) => {
            println!("Error Display:\n{}", e);
            // 输出应该是: Request handler: Validation stage 1: Logic error: value is too low
        }
    }
}