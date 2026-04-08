use thiserrorctx::{ctx, bail, ensure};
use thiserrorctx::Context; 

#[thiserrorctx::context_error]
pub enum AppError {
    #[error("Database constraint violated")]
    DbError,

    #[error("I/O failed")]
    IoError(#[from] std::io::Error),
}

fn do_db_query(id: i32) -> AppResult<()> {
    // 1. 使用 ensure! 进行快速校验 + 字符串格式化
    ensure!(id > 0, AppError::DbError, "Invalid user ID: {}", id);
    
    // 2. 使用 ctx! 宏代替繁琐的 format! 闭包
    let content = ctx!(
        std::fs::read_to_string("config.toml"), 
        "Failed reading config for user {}", id
    )?;

    // 3. 甚至可以直接 bail 退出
    if content.is_empty() {
        bail!(AppError::DbError, "File is completely empty!");
    }

    Ok(())
}

fn main() {
    if let Err(e) = do_db_query(-5) {
        // 打印错误链
        println!("{}", e);

        // 利用新增加的 root_cause，精准 match 到真正的原始错误！
        if let AppError::DbError = e.root_cause() {
            println!("We caught a genuine DbError!");
        }
    }
}