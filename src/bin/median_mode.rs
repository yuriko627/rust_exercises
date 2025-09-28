// Given a list of integers, use a vector and return
// the median (when sorted, the value in the middle position) and
// mode (the value that occurs most often; a hash map will be helpful here) of the list.
use std::collections::HashMap;

pub fn get_median(v: &Vec<i32>) -> i32 {
    let mut v = v.clone();
    v.sort();
    let median_idx = v.len() / 2;

    println!("sorted v: {v:?}");

    v[median_idx]
}

pub fn get_mode(v: &Vec<i32>) -> i32 {
    let mut map: HashMap<i32, usize> = HashMap::new();

    for n in v {
        if let Some(x) = map.get_mut(&n) {
            *x += 1;
        } else {
            map.insert(*n, 1);
        }
    }

    println!("hashmap: {map:?}");

    map
        .into_iter()
        .max_by(|x, y| x.1.cmp(&y.1))
        .map(|(k, _v)| k).expect("not returning Some(i32)")
}


fn main() {
	use rand::Rng;
	let mut rng = rand::rng();

	// Vec of i32 x 20 sampling from the range [0..10)
	let v: Vec<i32> = (0..20).map(|_| rng.random_range(0..10)).collect();
	println!("v: {v:?}");

	let median = get_median(&v);
	println!("median: {median}");

	println!("v printed in the main: {v:?}");

	let mode = get_mode(&v);
	println!("mode: {mode}");
	println!("v printed in the main: {v:?}");
}
