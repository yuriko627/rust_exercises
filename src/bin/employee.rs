// Using a hash map and vectors, create a text interface to allow a user to add employee names to a department in a company;
// for example, “Add Sally to Engineering” or “Add Amir to Sales.”
// Then let the user retrieve a list of all people in a department or all people in the company by department, sorted alphabetically.
use std::io;
use std::collections::HashMap;

fn add_employee(company: &mut HashMap<String, Vec<String>>) {

	println!("Add employee by typing 'Add [employee name] to [department name]'");

	let mut user_input = String::new();

	io::stdin()
		.read_line(&mut user_input)
		.expect("Failed to read line");

	let mut name = String::new();
	let mut department = String::new();

	let mut split = user_input.split_whitespace();

	split.next();

	if let Some(x) = split.next() {
		name = x.to_string();
	}

	split.next();

	if let Some(x) = split.next() {
		department = x.to_string();
	}

	println!("Adding {name:?} to department {department}...");

	// if the new employee is added to existing department, add the employee in the employee value vector
	// otherwise create a new entry
	company
		.entry(department)
		.and_modify(|e| e.push(name.clone()))
		.or_insert(vec![name]);

}

fn retrieve_employee_list(company: &HashMap<String, Vec<String>>) {

	for (dept, empls) in company {
		let mut empls = empls.clone();
		empls.sort();
		println!("{dept} department has employees: {empls:?}")
	}

}

fn main() {
	// key: department name, value: employees in the department in the vector
	let mut company: HashMap<String, Vec<String>>= HashMap::new();

	loop {
		println!("Choose what you want to do:");
		println!("	1) Add employee");
		println!("	2) Retrive employee list by department (in alphabetical order");
		println!("	q) Quit");

		let mut input = String::new();

		if io::stdin().read_line(&mut input).is_err() {
			println!("Failed to read input. Try again. \n");
			continue;
		}

		match input.trim() {
			"1" => add_employee(&mut company),
			"2" => retrieve_employee_list(&company),
			"q" => break,
			_ => println!("Please enter 1, 2, or q. \n")
		}
	}




}
