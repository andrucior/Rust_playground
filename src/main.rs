use std::io;
use std::fs::File;
use rand::prelude::*;
use std::io::prelude::*;

fn main() {
    'outer: loop {
        let result = 'inner: loop {
            println!("Podaj liczbę\n");
            let mut input = String::new();

            io::stdin()
                .read_line(&mut input)
                .expect("Błąd!");

            let trimmed = input.trim();

            let mut res = match trimmed.parse::<u64>()
            {
                Ok(i) => i,
                Err(_) => break 'inner true,
            };

            if res == 0 { break 'inner false; }

            let mut rnd = rand::rng();
            res += rnd.random_range(0..=5);
            println!("Nowa liczba {}", res);

            let array = tab_with_10_elements(res);
            let ans_array = is_array_collatze(array);
            let mut txt_file = File::create("xyz.txt")
                .expect("Failure");

            let content = ans_array
                .iter()
                .map(|x| x.to_string())
                .collect::<Vec<String>>()
                .join("\n");

            txt_file.write_all(content.as_bytes()).expect("Write failed");
        };

        if result {
            println!("Pętla zakończyła się z powodu błędu (true).");
        } else {
            println!("Pętla zakończyła się z woli użytkownika (false).");
        }

        let (boolean, second) = return_tuple_fn(3);
        if boolean {
            break 'outer;
        }
        println!("Liczba do kwadratu {}", second);
    }
}

fn tab_with_10_elements(x: u64) -> [u64; 10] {
    let mut new_array = [0u64; 10];
    for i in 0..10 {
        new_array[i] = x.pow(i as u32 + 1);
    }

    new_array
}

fn is_collatze(x: u64) -> bool {
    let mut next_x = x;

    for _i in 0..100 {
        if next_x == 4 || next_x == 2 || next_x == 1 {
            return true;
        } else if next_x % 2 == 0 {
            next_x = next_x / 2;
        } else {
            next_x = 3 * next_x + 1;
        }
    }

    false
}

fn is_array_collatze(x: [u64; 10]) -> [bool; 10] {
    let mut ans = [false; 10];
    for i in 0..10 {
        ans[i] = is_collatze(x[i]);
    }

    ans
}
fn return_tuple_fn(x: u64) -> (bool, u64) {
    (x % 2 == 1, x * x)
}