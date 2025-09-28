// Convert strings to pig latin. The first consonant of each word is moved to the end of the word and ay is added, so first becomes irst-fay. Words that start with a vowel have hay added to the end instead (apple becomes apple-hay). Keep in mind the details about UTF-8 encoding!

pub fn pig_latinfy(word: &String) -> String {
	let mut word = word.clone();
	// if the word starts with any of the vowel, concat the string with "-hay" using push_str
	if let Some(c) = word.chars().next() {
		if c == 'a'|| c == 'e' || c == 'i' || c == 'o' || c == 'u' {
			word.push_str("-hay");
		} else {
			word.remove(0);
			word.push('-');
			word.push(c);
			word.push_str("ay");
		}
	}
	word
}


pub fn main() {
	// testing vowel
	let word = String::from("apple");

	let converted_word = pig_latinfy(&word);

	println!("pig latin of {word} is {converted_word}");

	// testing consonant
	let word = String::from("first");

	let converted_word = pig_latinfy(&word);

	println!("pig latin of {word} is {converted_word}");

}
