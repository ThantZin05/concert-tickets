use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

// ------------------------------------------------------------
// Algorithm 1: BTreeMap
// Store each ticket price and how many tickets have that price.
// ------------------------------------------------------------

fn sell_tickets_btreemap(ticket_prices: &[i64], customer_limits: &[i64]) -> Vec<i64> {
    let mut tickets: BTreeMap<i64, usize> = BTreeMap::new();

    // Count how many tickets are available at each price.
    for &price in ticket_prices {
        *tickets.entry(price).or_insert(0) += 1;
    }

    let mut answers = Vec::with_capacity(customer_limits.len());

    for &limit in customer_limits {
        // Find the highest available price that does not exceed the limit.
        let price = tickets.range(..=limit).next_back().map(|(&price, _)| price);

        match price {
            Some(price) => {
                // Sell one ticket at this price.
                let count = tickets.get_mut(&price).unwrap();
                *count -= 1;

                // Remove the price when no tickets are left at this price.
                if *count == 0 {
                    tickets.remove(&price);
                }

                answers.push(price);
            }
            None => answers.push(-1),
        }
    }

    answers
}

// ------------------------------------------------------------
// Algorithm 2: BTreeSet
// Store each ticket as (price, ticket number) so duplicate prices
// can also be stored as separate entries.
// ------------------------------------------------------------

fn sell_tickets_btreeset(ticket_prices: &[i64], customer_limits: &[i64]) -> Vec<i64> {
    let mut tickets: BTreeSet<(i64, usize)> = BTreeSet::new();

    // The ticket number makes every entry unique, even when prices repeat.
    for (ticket_number, &price) in ticket_prices.iter().enumerate() {
        tickets.insert((price, ticket_number));
    }

    let mut answers = Vec::with_capacity(customer_limits.len());

    for &limit in customer_limits {
        // Find the last ticket whose price is less than or equal to the limit.
        let ticket = tickets.range(..=(limit, usize::MAX)).next_back().copied();

        match ticket {
            Some((price, ticket_number)) => {
                // Remove only this ticket. Other tickets with the same price stay.
                tickets.remove(&(price, ticket_number));
                answers.push(price);
            }
            None => answers.push(-1),
        }
    }

    answers
}

// ------------------------------------------------------------
// Input parsing: first line contains n and m, followed by the
// ticket prices and then the maximum price for each customer.
// ------------------------------------------------------------

fn parse_input(input: &str) -> (Vec<i64>, Vec<i64>) {
    let mut tokens = input.split_whitespace();

    let n: usize = tokens
        .next()
        .expect("Missing number of tickets")
        .parse()
        .expect("Invalid number of tickets");

    let m: usize = tokens
        .next()
        .expect("Missing number of customers")
        .parse()
        .expect("Invalid number of customers");

    let ticket_prices: Vec<i64> = tokens
        .by_ref()
        .take(n)
        .map(|token| token.parse().expect("Invalid ticket price"))
        .collect();

    let customer_limits: Vec<i64> = tokens
        .take(m)
        .map(|token| token.parse().expect("Invalid customer limit"))
        .collect();

    assert_eq!(ticket_prices.len(), n, "Incorrect number of ticket prices");
    assert_eq!(
        customer_limits.len(),
        m,
        "Incorrect number of customer limits"
    );

    (ticket_prices, customer_limits)
}

// ------------------------------------------------------------
// Benchmark: Each algorithm is measured 7 times per input file.
// The median measurement is reported.
// ------------------------------------------------------------

fn median_time<F>(mut algorithm: F, repetitions: usize) -> Duration
where
    F: FnMut() -> Vec<i64>,
{
    assert!(repetitions > 0, "At least one measurement is required");

    // One warm-up run is not included in the measurements.
    std::hint::black_box(algorithm());

    let mut measurements = Vec::with_capacity(repetitions);

    for _ in 0..repetitions {
        let start = Instant::now();
        let result = algorithm();
        std::hint::black_box(result);
        measurements.push(start.elapsed());
    }

    measurements.sort_unstable();
    measurements[measurements.len() / 2]
}

fn find_input_files(directory: &Path) -> Vec<PathBuf> {
    let mut input_files = Vec::new();

    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) => {
            eprintln!("Could not read {}: {}", directory.display(), error);
            return input_files;
        }
    };

    for entry in entries {
        match entry {
            Ok(entry) => {
                let path = entry.path();

                if path.extension().and_then(|extension| extension.to_str()) == Some("in")
                    && path.with_extension("out").exists()
                {
                    input_files.push(path);
                }
            }
            Err(error) => eprintln!("Could not read a directory entry: {}", error),
        }
    }

    input_files.sort();
    input_files
}

fn read_expected_output(filename: &Path) -> Vec<i64> {
    fs::read_to_string(filename)
        .expect("Could not read expected output")
        .split_whitespace()
        .map(|value| value.parse().expect("Invalid expected output"))
        .collect()
}

fn run_benchmark() {
    let repetitions = 7;
    let input_directory = Path::new("tests/inout");
    let input_files = find_input_files(input_directory);

    println!("Concert Tickets benchmark");
    println!("Measurements per algorithm: {}", repetitions);
    println!("Reported measurement: median of {} runs", repetitions);
    println!();

    if input_files.is_empty() {
        eprintln!(
            "No .in files found in {}. Check that the CSES test files have been downloaded.",
            input_directory.display()
        );
        return;
    }

    for (index, filename) in input_files.iter().enumerate() {
        let input_text = match fs::read_to_string(filename) {
            Ok(content) => content,
            Err(error) => {
                eprintln!("Could not read {}: {}", filename.display(), error);
                continue;
            }
        };

        let expected = read_expected_output(&filename.with_extension("out"));
        let (ticket_prices, customer_limits) = parse_input(&input_text);

        // Check both algorithms before measuring their execution times.
        let btreemap_result = sell_tickets_btreemap(&ticket_prices, &customer_limits);
        let btreeset_result = sell_tickets_btreeset(&ticket_prices, &customer_limits);

        assert_eq!(
            btreemap_result,
            expected,
            "BTreeMap result is incorrect for {}",
            filename.display()
        );

        assert_eq!(
            btreeset_result,
            expected,
            "BTreeSet result is incorrect for {}",
            filename.display()
        );

        // Benchmark both algorithms on the same input.
        let btreemap_time = median_time(
            || sell_tickets_btreemap(&ticket_prices, &customer_limits),
            repetitions,
        );

        let btreeset_time = median_time(
            || sell_tickets_btreeset(&ticket_prices, &customer_limits),
            repetitions,
        );

        let btreemap_ms = btreemap_time.as_secs_f64() * 1_000.0;
        let btreeset_ms = btreeset_time.as_secs_f64() * 1_000.0;

        let test_name = filename
            .file_name()
            .map(|name| name.to_string_lossy())
            .unwrap_or_else(|| "unknown".into());

        println!("Test case {}: {}", index + 1, test_name);
        println!("Number of tickets: {}", ticket_prices.len());
        println!("Number of customers: {}", customer_limits.len());
        println!("Number of answers: {}", expected.len());
        println!("BTreeMap: {:.3} ms", btreemap_ms);
        println!("BTreeSet: {:.3} ms", btreeset_ms);
        println!();
    }
}

// ------------------------------------------------------------
// Main: normal CSES mode or benchmark mode
// ------------------------------------------------------------

// CSES problem: https://cses.fi/problemset/task/1091/
// CSES Submission: https://cses.fi/problemset/result/19604175/
fn main() {
    if std::env::args().any(|argument| argument == "--benchmark") {
        run_benchmark();
        return;
    }

    let mut input = String::new();

    io::stdin()
        .read_to_string(&mut input)
        .expect("Failed to read input");

    let (ticket_prices, customer_limits) = parse_input(&input);
    let answers = sell_tickets_btreemap(&ticket_prices, &customer_limits);

    for answer in answers {
        println!("{}", answer);
    }
}

// ------------------------------------------------------------
// Unit tests for both algorithms and the input parser
// ------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::{parse_input, sell_tickets_btreemap, sell_tickets_btreeset};

    #[test]
    fn sample_input_returns_expected_tickets() {
        let ticket_prices = vec![5, 3, 7, 8, 5];
        let customer_limits = vec![4, 8, 3];
        let expected = vec![3, 8, -1];

        assert_eq!(
            sell_tickets_btreemap(&ticket_prices, &customer_limits),
            expected
        );
        assert_eq!(
            sell_tickets_btreeset(&ticket_prices, &customer_limits),
            expected
        );
    }

    #[test]
    fn duplicate_ticket_prices_are_sold_one_by_one() {
        let ticket_prices = vec![5, 5, 5, 7];
        let customer_limits = vec![5, 5, 5, 7];
        let expected = vec![5, 5, 5, 7];

        assert_eq!(
            sell_tickets_btreemap(&ticket_prices, &customer_limits),
            expected
        );
        assert_eq!(
            sell_tickets_btreeset(&ticket_prices, &customer_limits),
            expected
        );
    }

    #[test]
    fn no_ticket_is_affordable() {
        let ticket_prices = vec![5, 7, 10];
        let customer_limits = vec![4, 2, 1];
        let expected = vec![-1, -1, -1];

        assert_eq!(
            sell_tickets_btreemap(&ticket_prices, &customer_limits),
            expected
        );
        assert_eq!(
            sell_tickets_btreeset(&ticket_prices, &customer_limits),
            expected
        );
    }

    #[test]
    fn chooses_the_highest_price_within_each_limit() {
        let ticket_prices = vec![1, 4, 6, 8];
        let customer_limits = vec![6, 8, 10, 3];
        let expected = vec![6, 8, 4, 1];

        assert_eq!(
            sell_tickets_btreemap(&ticket_prices, &customer_limits),
            expected
        );
        assert_eq!(
            sell_tickets_btreeset(&ticket_prices, &customer_limits),
            expected
        );
    }

    #[test]
    fn all_tickets_can_be_sold_at_the_same_price() {
        let ticket_prices = vec![2, 2, 2];
        let customer_limits = vec![2, 2, 2, 2];
        let expected = vec![2, 2, 2, -1];

        assert_eq!(
            sell_tickets_btreemap(&ticket_prices, &customer_limits),
            expected
        );
        assert_eq!(
            sell_tickets_btreeset(&ticket_prices, &customer_limits),
            expected
        );
    }

    #[test]
    fn both_algorithms_agree_on_various_inputs() {
        let test_cases = vec![
            (vec![5, 3, 7, 8, 5], vec![4, 8, 3]),
            (vec![1, 1, 1, 1], vec![1, 1, 1, 1]),
            (vec![2, 4, 6, 8], vec![8, 7, 5, 3]),
            (vec![10, 20, 30], vec![5, 15, 25, 35]),
        ];

        for (ticket_prices, customer_limits) in test_cases {
            assert_eq!(
                sell_tickets_btreemap(&ticket_prices, &customer_limits),
                sell_tickets_btreeset(&ticket_prices, &customer_limits)
            );
        }
    }

    #[test]
    fn parser_reads_ticket_prices_and_customer_limits() {
        let (ticket_prices, customer_limits) = parse_input("5 3\n5 3 7 8 5\n4 8 3\n");

        assert_eq!(ticket_prices, vec![5, 3, 7, 8, 5]);
        assert_eq!(customer_limits, vec![4, 8, 3]);
    }
}
