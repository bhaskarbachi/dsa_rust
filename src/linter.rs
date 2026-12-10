mod stack;

use stack::Stack;

#[derive(Debug)]
pub enum BracketError {
    WrongMatchingBrackets(char, char),
    OpeningBracketNotFound(char),
    UnclosedOpeningBrackets(Stack<char>),
}

const OPEN_BRACKETS: [char; 3] = ['(', '[', '{'];
const CLOSING_BRACKETS: [char; 3] = [')', ']', '}'];

// checks in given code does all brackets have counter parts at correct place.
pub fn bracket(code: &str) -> Result<(), BracketError> {
    // create new stack
    let mut bracket_stack = Stack::new();

    for c in code.chars() {
        if is_open_bracket(c) {
            bracket_stack.push(c);
        } else if is_close_bracket(c) {
            let Some(open_bracket) = bracket_stack.pop() else {
                return Err(BracketError::OpeningBracketNotFound(c));
            };
            if !is_matching_bracket(open_bracket, c) {
                return Err(BracketError::WrongMatchingBrackets(open_bracket, c));
            }
        }
    }
    if !bracket_stack.is_empty() {
        return Err(BracketError::UnclosedOpeningBrackets(bracket_stack));
    }
    Ok(())
}

fn is_open_bracket(bracket: char) -> bool {
    OPEN_BRACKETS.contains(&bracket)
}

fn is_close_bracket(bracket: char) -> bool {
    CLOSING_BRACKETS.contains(&bracket)
}

fn is_matching_bracket(opening: char, closing: char) -> bool {
    matches!((opening, closing), ('(', ')') | ('[', ']') | ('{', '}'))
}
