use std::collections::{HashMap, VecDeque};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::vec::Vec;

const INPUT_FILE: &str = "day_01.txt";

#[derive(Debug, Clone)]
struct IdRanking {
    id: u32,
    occur: u32,
}

fn main() {
    // solution - day 01.

    // the shed is a mess.
    // a group of elves needed to find the top 3 most common IDs in the lists.
    // by multiplying these three IDs, we can validate the results.

    // load the input, a file with a list of ids. create a raking of repetead ids with this.
    let mut ranking: HashMap<u32, u32> = HashMap::new();
    match File::open(INPUT_FILE) {
        Err(err) => {
            panic!("Error to open {} file: {}", INPUT_FILE, err);
        }
        Ok(file) => {
            let buf = BufReader::new(file);
            for line in buf.lines() {
                let number: u32 = line.unwrap().parse().unwrap();
                // println!("{}", number);

                // if already exists, should inc the ranking
                match ranking.insert(number, 1) {
                    None => { /* inserted */ }
                    Some(_total) => {
                        ranking.insert(number, _total + 1);
                    }
                }
            }
        }
    };

    // podium list work as a fixed sized list
    const PODIUM_SIZE: usize = 3;
    let mut podium_highest: VecDeque<IdRanking> = VecDeque::with_capacity(PODIUM_SIZE);
    let mut podium_lowest: VecDeque<IdRanking> = VecDeque::with_capacity(PODIUM_SIZE);

    // create a podium based on the ocurrence of the id
    for (i, (k, v)) in ranking.drain().enumerate() {
        let new_id = IdRanking { id: k, occur: v };

        // push first elements
        if i < PODIUM_SIZE {
            podium_highest.push_front(new_id.clone());
            podium_lowest.push_front(new_id.clone());
            continue;
        }

        // highest
        for (ii, id) in podium_highest.iter().enumerate() {
            if v > id.occur {
                podium_highest.insert(ii, new_id.clone());
                podium_highest.pop_back(); // keep the size of the podium fixed
                break;
            }
        }

        // lowest
        for (ii, id) in podium_lowest.iter().enumerate() {
            if v < id.occur {
                podium_lowest.insert(ii, new_id.clone());
                podium_lowest.pop_back(); // keep the size of the podium fixed
                break;
            }
        }
    }
    // println!("{:?}", podium_highest);
    // println!("{:?}", podium_lowest);

    // print results:
    println!("id, \ttotal");
    let mut podium_highest_ids = Vec::new();
    for id in podium_highest.iter() {
        println!("{}\t{}", id.id, id.occur);
        podium_highest_ids.push(id.id);
    }
    let result_highest: u32 = podium_highest_ids.iter().product();
    println!("product: {}", result_highest);

    println!("\nid, \ttotal");
    let mut podium_lowest_ids = Vec::new();
    for id in podium_lowest.iter() {
        println!("{}\t{}", id.id, id.occur);
        podium_lowest_ids.push(id.id);
    }
    let result_lowest: u32 = podium_lowest_ids.iter().product();
    println!("product: {}", result_lowest);
}
