# thiserrorctx

thiserror power + anyhow convenience.

thiserrorctx is a macro-based library that extends thiserror to support context stacking (like anyhow), while keeping your errors strongly typed.

## Installation

```
[dependencies]
thiserrorctx = "1.0"
thiserror = "2.0"
```

## Quick Start

Simply apply the attribute to your error enum. The macro generates a wrapper struct and a Result alias for you.

````rust
use thiserrorctx::{context_error, Context};

#[context_error]
pub enum MyError {
    #[error("IO failed: {0}")]
    Io(#[from] std::io::Error),

    #[error("Logic failed: {0}")]
    Logic(String),
}

// The macro automatically generates:
// 1. struct MyCtxError { error: MyError, context: Vec<String> }
// 2. type MyResult<T> = Result<T, MyCtxError>;

fn internal_task() -> Result<(), std::io::Error> {
    Err(std::io::Error::other("disk full"))
}

fn do_job() -> MyResult<()> {
    internal_task().context("Failed to execute internal task")?;
    Ok(())
}

fn main() {
    if let Err(e) = do_job() {
        println!("{}", e); 
    }
}
````

By default, if your enum ends with Error (e.g., AppError), the generated types are AppCtxError and AppResult. You can customize this:

```rust
#[context_error(name = "MyWrapper", result = "MyRes")]
pub enum MyError {
    // ...
}
```

## License

MIT