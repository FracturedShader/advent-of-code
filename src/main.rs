mod common;
mod year_2015;
mod year_2022;
mod year_2023;
mod year_2024;
mod year_2025;
mod year_2026;

fn main() {
    let mut args = std::env::args();

    if args.len() == 1 {
        println!(
            "This application expects at least one argument in the form YYYY-DD-PP \
            (year-day-part) optionally followed by a puzzle input path."
        );
        println!(
            "If a puzzle requires input it will look for YYYY-DD.txt in the current \
            directory and a 'data' folder before falling back to stdin."
        );
        println!("The following solutions are implemented:");

        for (year, solved) in [
            (2015, year_2015::DAYS_SOLVED),
            (2022, year_2022::DAYS_SOLVED),
            (2023, year_2023::DAYS_SOLVED),
            (2024, year_2024::DAYS_SOLVED),
            (2025, year_2025::DAYS_SOLVED),
            (2026, year_2026::DAYS_SOLVED),
        ] {
            print!(" - {year}: The first ");

            if solved == 1 {
                print!("day is");
            } else {
                print!("{solved} days are");
            }

            println!(" complete.");
        }

        return;
    }

    let parts = args
        .nth(1)
        .unwrap()
        .split('-')
        .filter_map(|p| p.parse().ok())
        .collect::<Vec<i32>>();

    if parts.len() != 3 {
        eprintln!("Expected argument to be YYYY-DD-PP");
        return;
    }

    let year = parts[0];
    let day = parts[1];
    let part = parts[2];

    match year {
        2015 => year_2015::run_solution(day, part),
        2022 => year_2022::run_solution(day, part),
        2023 => year_2023::run_solution(day, part),
        2024 => year_2024::run_solution(day, part),
        2025 => year_2025::run_solution(day, part),
        2026 => year_2026::run_solution(day, part),
        _ => eprintln!("No solutions found for the year {year}"),
    }
}
