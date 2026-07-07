// examples/ch07/03_drop.rs
// Rust 2024 edition

struct Custom {
    data: String,
}

impl Drop for Custom {
    fn drop(&mut self) {
        println!("释放: {}", self.data);
    }
}

fn main() {
    // 1. 变量离开作用域时, 自动调用 drop
    {
        let _a = Custom { data: "A".to_string() };
        let _b = Custom { data: "B".to_string() };
        println!("块内, 即将结束");
    }   // _b 先 drop, _a 后 drop (与声明相反的顺序)

    println!("---");

    // 2. 可以手动提前 drop
    let c = Custom { data: "C".to_string() };
    println!("c 创建");
    drop(c);   // 显式调用, 立即释放
    println!("c 已 drop, 后续不能再用 c");

    println!("---");

    // 3. 整型等 Copy 类型, 没有 drop
    let x = 5;
    let _y = x;   // 复制, 离开作用域无操作
    println!("x = {}, 无 drop", x);
}