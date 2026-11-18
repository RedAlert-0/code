use std::fs::File;
use std::io::{self, Read, Write};

const FINISH: usize = 30;

#[derive(Clone, Copy)]
enum Cell {
    Normal,
    SkipTurn,
    GoBack3,
    JumpForward5,
    Finish,
}

struct Player {
    name: String,
    position: usize,
    skip_turn: bool,
}

fn board() -> [Cell; FINISH + 1] {
    let mut board = [Cell::Normal; FINISH + 1];
    for position in [5, 15, 24] {
        board[position] = Cell::SkipTurn;
    }
    for position in [8, 18, 27] {
        board[position] = Cell::GoBack3;
    }
    for position in [3, 12, 21] {
        board[position] = Cell::JumpForward5;
    }
    board[FINISH] = Cell::Finish;
    board
}

fn roll_die(random: &mut File) -> io::Result<usize> {
    // Rejection sampling avoids bias when mapping bytes to six outcomes.
    loop {
        let mut byte = [0u8; 1];
        random.read_exact(&mut byte)?;
        if byte[0] < 252 {
            return Ok(usize::from(byte[0] % 6) + 1);
        }
    }
}

fn read_line(prompt: &str) -> io::Result<Option<String>> {
    print!("{prompt}");
    io::stdout().flush()?;
    let mut line = String::new();
    if io::stdin().read_line(&mut line)? == 0 {
        return Ok(None);
    }
    Ok(Some(line.trim().to_owned()))
}

fn main() -> io::Result<()> {
    let mut random = File::open("/dev/urandom")?;
    let board = board();
    let mut players = [
        Player {
            name: "Игрок 1".into(),
            position: 0,
            skip_turn: false,
        },
        Player {
            name: "Игрок 2".into(),
            position: 0,
            skip_turn: false,
        },
    ];

    println!("Кинь-двинь: два игрока движутся от старта до клетки {FINISH}.");
    println!("Клетки: пропуск хода — 5, 15, 24; назад на 3 — 8, 18, 27; вперёд на 5 — 3, 12, 21.");
    println!("Событие срабатывает только на клетке, достигнутой броском. Для выхода введите q.\n");

    loop {
        for player in &mut players {
            if player.skip_turn {
                println!("{} пропускает ход.", player.name);
                player.skip_turn = false;
                continue;
            }

            let Some(input) = read_line(&format!(
                "{} на клетке {}. Нажмите Enter для броска: ",
                player.name, player.position
            ))?
            else {
                println!("\nИгра завершена.");
                return Ok(());
            };
            if input.eq_ignore_ascii_case("q") {
                println!("Игра завершена.");
                return Ok(());
            }

            let roll = roll_die(&mut random)?;
            player.position = (player.position + roll).min(FINISH);
            println!(
                "Выпало {roll}. {} на клетке {}.",
                player.name, player.position
            );

            match board[player.position] {
                Cell::Normal => {}
                Cell::SkipTurn => {
                    player.skip_turn = true;
                    println!("Пропуск следующего хода!");
                }
                Cell::GoBack3 => {
                    player.position = player.position.saturating_sub(3);
                    println!("Назад на 3 клетки: теперь {}.", player.position);
                }
                Cell::JumpForward5 => {
                    player.position = (player.position + 5).min(FINISH);
                    println!("Вперёд на 5 клеток: теперь {}.", player.position);
                }
                Cell::Finish => {}
            }

            if player.position == FINISH {
                println!("{} достигает финиша и побеждает!", player.name);
                return Ok(());
            }
            println!();
        }
    }
}
