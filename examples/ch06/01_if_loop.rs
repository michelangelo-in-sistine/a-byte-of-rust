// examples/ch06/01_if_loop.rs
// Rust 2024 edition

fn main() {
    // ===== if / else if / else =====
    let n = 7;
    if n < 0 {
        println!("{} 是负数", n);
    } else if n == 0 {
        println!("0");
    } else if n % 2 == 0 {
        println!("{} 是正偶数", n);
    } else {
        println!("{} 是正奇数", n);
    }

    // if 是表达式, 可以直接赋值
    let parity = if n % 2 == 0 { "偶" } else { "奇" };
    println!("{} 是 {} 数", n, parity);

    // ===== loop: 无限循环 (用 break 退出) =====
    let mut count = 0;
    loop {
        count += 1;
        if count == 3 {
            break;   // 跳出循环
        }
        if count % 2 == 0 {
            continue;   // 跳过后续, 下一轮
        }
        println!("loop: count = {}", count);
    }

    // loop 返回值: break value
    let result = loop {
        count += 1;
        if count == 10 {
            break count * 2;   // break 带值, 作为 loop 表达式的值
        }
    };
    println!("loop 返回: {}", result);   // 20

    // ===== 嵌套循环 + 标签 =====
    let mut found = false;
    'outer: for i in 1..=3 {
        for j in 1..=3 {
            if i == 2 && j == 2 {
                println!("break outer at ({},{})", i, j);
                found = true;
                break 'outer;   // 直接跳出外层
            }
            if j == 2 {
                continue;   // 演示 continue
            }
            println!("({}, {})", i, j);
        }
    }
    if found {
        println!("找到 (2,2) 后跳出");
    }
}