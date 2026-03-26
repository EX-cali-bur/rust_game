//! Nom Parser Module
//! 
//! This module demonstrates:
//! - Parser combinators with nom
//! - Parsing game commands
//! - Parsing configuration files
//! - Parsing custom DSL

use nom::{
    IResult,
    branch::alt,
    bytes::complete::{tag, take_until, take_while, take_while1, is_a},
    character::complete::{char, digit1, multispace0, multispace1, newline, space0, space1, alpha1, alphanumeric1},
    combinator::{map, map_res, opt, recognize, value, cut, all_consuming},
    multi::{many0, many1, separated_list0, separated_list1},
    sequence::{delimited, pair, preceded, terminated, tuple, separated_pair},
    error::{ParseError, ErrorKind, VerboseError},
};

use crate::error_system::{GameError, GameResult};

/// Game command types
#[derive(Debug, Clone, PartialEq)]
pub enum GameCommand {
    /// Move in a direction
    Move { direction: Direction, distance: Option<u32> },
    /// Jump
    Jump,
    /// Attack
    Attack { target: Option<String> },
    /// Interact with object
    Interact { object: String },
    /// Use item
    Use { item: String },
    /// Equip item
    Equip { item: String },
    /// Unequip item
    Unequip { slot: String },
    /// Cast spell
    Cast { spell: String, target: Option<String> },
    /// Talk to NPC
    Talk { npc: String },
    /// Trade with NPC
    Trade { npc: String },
    /// Open inventory
    Inventory,
    /// Check stats
    Stats,
    /// Check quest log
    Quests,
    /// Use skill
    Skill { name: String },
    /// Emote
    Emote { emote: String },
    /// Whisper to player
    Whisper { player: String, message: String },
    /// Say in chat
    Say { message: String },
    /// Shout in chat
    Shout { message: String },
    /// Help command
    Help { topic: Option<String> },
    /// Quit game
    Quit,
}

/// Direction enum
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Direction {
    North,
    South,
    East,
    West,
    Up,
    Down,
    Forward,
    Backward,
    Left,
    Right,
}

impl Direction {
    /// Parse direction from string
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "north" | "n" => Some(Self::North),
            "south" | "s" => Some(Self::South),
            "east" | "e" => Some(Self::East),
            "west" | "w" => Some(Self::West),
            "up" | "u" => Some(Self::Up),
            "down" | "d" => Some(Self::Down),
            "forward" | "f" => Some(Self::Forward),
            "backward" | "back" | "b" => Some(Self::Backward),
            "left" | "l" => Some(Self::Left),
            "right" | "r" => Some(Self::Right),
            _ => None,
        }
    }
}

/// Parse a direction
fn parse_direction(input: &str) -> IResult<&str, Direction> {
    alt((
        value(Direction::North, alt((tag("north"), tag("n")))),
        value(Direction::South, alt((tag("south"), tag("s")))),
        value(Direction::East, alt((tag("east"), tag("e")))),
        value(Direction::West, alt((tag("west"), tag("w")))),
        value(Direction::Up, alt((tag("up"), tag("u")))),
        value(Direction::Down, alt((tag("down"), tag("d")))),
        value(Direction::Forward, alt((tag("forward"), tag("f")))),
        value(Direction::Backward, alt((tag("backward"), tag("back"), tag("b")))),
        value(Direction::Left, alt((tag("left"), tag("l")))),
        value(Direction::Right, alt((tag("right"), tag("r")))),
    ))(input)
}

/// Parse a number
fn parse_number(input: &str) -> IResult<&str, u32> {
    map_res(digit1, |s: &str| s.parse::<u32>())(input)
}

/// Parse an identifier (word)
fn parse_identifier(input: &str) -> IResult<&str, &str> {
    recognize(
        pair(
            alt((alpha1, tag("_"))),
            many0(alt((alphanumeric1, tag("_"), tag("-")))),
        )
    )(input)
}

/// Parse a quoted string
fn parse_quoted_string(input: &str) -> IResult<&str, String> {
    delimited(
        char('"'),
        map(
            recognize(many0(alt((
                take_while1(|c: char| c != '"' && c != '\\'),
                tag("\\\""),
                tag("\\\\"),
            )))),
            |s: &str| s.to_string(),
        ),
        char('"'),
    )(input)
}

/// Parse a word (non-whitespace)
fn parse_word(input: &str) -> IResult<&str, &str> {
    take_while1(|c: char| !c.is_whitespace())(input)
}

/// Parse rest of line as message
fn parse_message(input: &str) -> IResult<&str, String> {
    map(
        take_while(|c: char| c != '\n'),
        |s: &str| s.trim().to_string(),
    )(input)
}

/// Parse move command
fn parse_move(input: &str) -> IResult<&str, GameCommand> {
    let (input, _) = alt((tag("move"), tag("go"), tag("walk")))(input)?;
    let (input, _) = space1(input)?;
    let (input, direction) = parse_direction(input)?;
    let (input, distance) = opt(preceded(space1, parse_number))(input)?;
    
    Ok((input, GameCommand::Move { direction, distance }))
}

/// Parse jump command
fn parse_jump(input: &str) -> IResult<&str, GameCommand> {
    value(GameCommand::Jump, tag("jump"))(input)
}

/// Parse attack command
fn parse_attack(input: &str) -> IResult<&str, GameCommand> {
    let (input, _) = tag("attack")(input)?;
    let (input, target) = opt(preceded(space1, map(parse_word, |s| s.to_string())))(input)?;
    
    Ok((input, GameCommand::Attack { target }))
}

/// Parse interact command
fn parse_interact(input: &str) -> IResult<&str, GameCommand> {
    let (input, _) = alt((tag("interact"), tag("use")))(input)?;
    let (input, _) = space1(input)?;
    let (input, object) = map(parse_word, |s| s.to_string())(input)?;
    
    Ok((input, GameCommand::Interact { object }))
}

/// Parse use item command
fn parse_use_item(input: &str) -> IResult<&str, GameCommand> {
    let (input, _) = tag("use")(input)?;
    let (input, _) = space1(input)?;
    let (input, item) = map(parse_word, |s| s.to_string())(input)?;
    
    Ok((input, GameCommand::Use { item }))
}

/// Parse equip command
fn parse_equip(input: &str) -> IResult<&str, GameCommand> {
    let (input, _) = tag("equip")(input)?;
    let (input, _) = space1(input)?;
    let (input, item) = map(parse_word, |s| s.to_string())(input)?;
    
    Ok((input, GameCommand::Equip { item }))
}

/// Parse unequip command
fn parse_unequip(input: &str) -> IResult<&str, GameCommand> {
    let (input, _) = tag("unequip")(input)?;
    let (input, _) = space1(input)?;
    let (input, slot) = map(parse_word, |s| s.to_string())(input)?;
    
    Ok((input, GameCommand::Unequip { slot }))
}

/// Parse cast spell command
fn parse_cast(input: &str) -> IResult<&str, GameCommand> {
    let (input, _) = tag("cast")(input)?;
    let (input, _) = space1(input)?;
    let (input, spell) = map(parse_word, |s| s.to_string())(input)?;
    let (input, target) = opt(preceded(
        tuple((space0, tag("on"), space1)),
        map(parse_word, |s| s.to_string()),
    ))(input)?;
    
    Ok((input, GameCommand::Cast { spell, target }))
}

/// Parse talk command
fn parse_talk(input: &str) -> IResult<&str, GameCommand> {
    let (input, _) = alt((tag("talk"), tag("speak")))(input)?;
    let (input, _) = space1(input)?;
    let (input, _) = opt(tag("to"))(input)?;
    let (input, _) = opt(space1)(input)?;
    let (input, npc) = map(parse_word, |s| s.to_string())(input)?;
    
    Ok((input, GameCommand::Talk { npc }))
}

/// Parse trade command
fn parse_trade(input: &str) -> IResult<&str, GameCommand> {
    let (input, _) = tag("trade")(input)?;
    let (input, _) = space1(input)?;
    let (input, _) = opt(tag("with"))(input)?;
    let (input, _) = opt(space1)(input)?;
    let (input, npc) = map(parse_word, |s| s.to_string())(input)?;
    
    Ok((input, GameCommand::Trade { npc }))
}

/// Parse inventory command
fn parse_inventory(input: &str) -> IResult<&str, GameCommand> {
    value(GameCommand::Inventory, alt((tag("inventory"), tag("inv"), tag("i"))))(input)
}

/// Parse stats command
fn parse_stats(input: &str) -> IResult<&str, GameCommand> {
    value(GameCommand::Stats, alt((tag("stats"), tag("status"), tag("st"))))(input)
}

/// Parse quests command
fn parse_quests(input: &str) -> IResult<&str, GameCommand> {
    value(GameCommand::Quests, alt((tag("quests"), tag("quest"), tag("q"))))(input)
}

/// Parse skill command
fn parse_skill(input: &str) -> IResult<&str, GameCommand> {
    let (input, _) = tag("skill")(input)?;
    let (input, _) = space1(input)?;
    let (input, name) = map(parse_word, |s| s.to_string())(input)?;
    
    Ok((input, GameCommand::Skill { name }))
}

/// Parse emote command
fn parse_emote(input: &str) -> IResult<&str, GameCommand> {
    let (input, _) = char('/')(input)?;
    let (input, emote) = map(parse_word, |s| s.to_string())(input)?;
    
    Ok((input, GameCommand::Emote { emote }))
}

/// Parse whisper command
fn parse_whisper(input: &str) -> IResult<&str, GameCommand> {
    let (input, _) = tag("/w")(input)?;
    let (input, _) = space1(input)?;
    let (input, player) = map(parse_word, |s| s.to_string())(input)?;
    let (input, _) = space1(input)?;
    let (input, message) = parse_message(input)?;
    
    Ok((input, GameCommand::Whisper { player, message }))
}

/// Parse say command
fn parse_say(input: &str) -> IResult<&str, GameCommand> {
    let (input, _) = alt((tag("/say"), tag("/s")))(input)?;
    let (input, _) = space1(input)?;
    let (input, message) = parse_message(input)?;
    
    Ok((input, GameCommand::Say { message }))
}

/// Parse shout command
fn parse_shout(input: &str) -> IResult<&str, GameCommand> {
    let (input, _) = alt((tag("/shout"), tag("/yell"), tag("/y")))(input)?;
    let (input, _) = space1(input)?;
    let (input, message) = parse_message(input)?;
    
    Ok((input, GameCommand::Shout { message }))
}

/// Parse help command
fn parse_help(input: &str) -> IResult<&str, GameCommand> {
    let (input, _) = tag("help")(input)?;
    let (input, topic) = opt(preceded(space1, map(parse_word, |s| s.to_string())))(input)?;
    
    Ok((input, GameCommand::Help { topic }))
}

/// Parse quit command
fn parse_quit(input: &str) -> IResult<&str, GameCommand> {
    value(
        GameCommand::Quit,
        alt((tag("quit"), tag("exit"), tag("logout"), tag("/quit"), tag("/exit"))),
    )(input)
}

/// Parse any game command
pub fn parse_command(input: &str) -> IResult<&str, GameCommand> {
    let input = input.trim();
    
    alt((
        parse_move,
        parse_jump,
        parse_attack,
        parse_interact,
        parse_use_item,
        parse_equip,
        parse_unequip,
        parse_cast,
        parse_talk,
        parse_trade,
        parse_inventory,
        parse_stats,
        parse_quests,
        parse_skill,
        parse_whisper,
        parse_say,
        parse_shout,
        parse_emote,
        parse_help,
        parse_quit,
    ))(input)
}

/// Parse command with error handling
pub fn parse_game_command(input: &str) -> GameResult<GameCommand> {
    match parse_command(input) {
        Ok((remaining, cmd)) => {
            if remaining.trim().is_empty() {
                Ok(cmd)
            } else {
                Err(GameError::Parser {
                    message: format!("Unexpected trailing input: {}", remaining),
                    position: input.len() - remaining.len(),
                })
            }
        }
        Err(e) => Err(GameError::Parser {
            message: format!("Parse error: {:?}", e),
            position: 0,
        }),
    }
}

/// Configuration file parser
pub mod config {
    use super::*;
    use std::collections::HashMap;
    
    /// Configuration entry
    #[derive(Debug, Clone, PartialEq)]
    pub enum ConfigValue {
        String(String),
        Number(f64),
        Boolean(bool),
        List(Vec<ConfigValue>),
        Map(HashMap<String, ConfigValue>),
    }
    
    /// Parse a boolean
    fn parse_bool(input: &str) -> IResult<&str, bool> {
        alt((
            value(true, alt((tag("true"), tag("yes"), tag("on"), tag("1")))),
            value(false, alt((tag("false"), tag("no"), tag("off"), tag("0")))),
        ))(input)
    }
    
    /// Parse a number (integer or float)
    fn parse_number_value(input: &str) -> IResult<&str, f64> {
        map_res(
            recognize(tuple((
                opt(char('-')),
                digit1,
                opt(tuple((char('.'), digit1))),
            ))),
            |s: &str| s.parse::<f64>(),
        )(input)
    }
    
    /// Parse a string value
    fn parse_string_value(input: &str) -> IResult<&str, String> {
        alt((
            parse_quoted_string,
            map(parse_word, |s| s.to_string()),
        ))(input)
    }
    
    /// Parse a config value
    fn parse_value(input: &str) -> IResult<&str, ConfigValue> {
        alt((
            map(parse_bool, ConfigValue::Boolean),
            map(parse_number_value, ConfigValue::Number),
            map(parse_string_value, ConfigValue::String),
        ))(input)
    }
    
    /// Parse a key-value pair
    fn parse_key_value(input: &str) -> IResult<&str, (String, ConfigValue)> {
        let (input, key) = map(parse_identifier, |s| s.to_string())(input)?;
        let (input, _) = delimited(space0, char('='), space0)(input)?;
        let (input, value) = parse_value(input)?;
        
        Ok((input, (key, value)))
    }
    
    /// Parse a config file
    pub fn parse_config(input: &str) -> IResult<&str, HashMap<String, ConfigValue>> {
        let (input, pairs) = separated_list0(
            newline,
            delimited(space0, parse_key_value, space0),
        )(input)?;
        
        let config: HashMap<String, ConfigValue> = pairs.into_iter().collect();
        Ok((input, config))
    }
}

/// Expression parser for a simple DSL
pub mod expression {
    use super::*;
    
    /// Expression types
    #[derive(Debug, Clone, PartialEq)]
    pub enum Expr {
        Number(f64),
        Variable(String),
        Add(Box<Expr>, Box<Expr>),
        Subtract(Box<Expr>, Box<Expr>),
        Multiply(Box<Expr>, Box<Expr>),
        Divide(Box<Expr>, Box<Expr>),
        Call { name: String, args: Vec<Expr> },
    }
    
    /// Parse a number expression
    fn parse_number_expr(input: &str) -> IResult<&str, Expr> {
        map(parse_number_value, Expr::Number)(input)
    }
    
    /// Parse a variable expression
    fn parse_variable_expr(input: &str) -> IResult<&str, Expr> {
        map(parse_identifier, |s| Expr::Variable(s.to_string()))(input)
    }
    
    /// Parse a factor (number, variable, or parenthesized expression)
    fn parse_factor(input: &str) -> IResult<&str, Expr> {
        alt((
            parse_number_expr,
            parse_variable_expr,
            delimited(
                tuple((space0, char('('), space0)),
                parse_expr,
                tuple((space0, char(')'), space0)),
            ),
        ))(input)
    }
    
    /// Parse a term (multiplication/division)
    fn parse_term(input: &str) -> IResult<&str, Expr> {
        let (input, first) = parse_factor(input)?;
        
        let (input, rest) = many0(tuple((
            delimited(space0, alt((char('*'), char('/'))), space0),
            parse_factor,
        )))(input)?;
        
        let result = rest.into_iter().fold(first, |acc, (op, expr)| {
            match op {
                '*' => Expr::Multiply(Box::new(acc), Box::new(expr)),
                '/' => Expr::Divide(Box::new(acc), Box::new(expr)),
                _ => unreachable!(),
            }
        });
        
        Ok((input, result))
    }
    
    /// Parse an expression (addition/subtraction)
    fn parse_expr(input: &str) -> IResult<&str, Expr> {
        let (input, first) = parse_term(input)?;
        
        let (input, rest) = many0(tuple((
            delimited(space0, alt((char('+'), char('-'))), space0),
            parse_term,
        )))(input)?;
        
        let result = rest.into_iter().fold(first, |acc, (op, expr)| {
            match op {
                '+' => Expr::Add(Box::new(acc), Box::new(expr)),
                '-' => Expr::Subtract(Box::new(acc), Box::new(expr)),
                _ => unreachable!(),
            }
        });
        
        Ok((input, result))
    }
    
    /// Parse a function call
    fn parse_call(input: &str) -> IResult<&str, Expr> {
        let (input, name) = parse_identifier(input)?;
        let (input, _) = char('(')(input)?;
        let (input, args) = separated_list0(
            delimited(space0, char(','), space0),
            parse_expr,
        )(input)?;
        let (input, _) = char(')')(input)?;
        
        Ok((input, Expr::Call {
            name: name.to_string(),
            args,
        }))
    }
    
    /// Parse any expression
    pub fn parse_expression(input: &str) -> IResult<&str, Expr> {
        alt((parse_call, parse_expr))(input)
    }
}

/// Command parser that returns helpful error messages
pub struct CommandParser;

impl CommandParser {
    /// Parse a command and return a helpful message on failure
    pub fn parse(input: &str) -> Result<GameCommand, String> {
        match parse_game_command(input) {
            Ok(cmd) => Ok(cmd),
            Err(e) => {
                let suggestions = Self::suggest_commands(input);
                Err(format!("Unknown command '{}'. Did you mean: {}?", 
                    input, suggestions.join(", ")))
            }
        }
    }
    
    /// Suggest similar commands
    fn suggest_commands(input: &str) -> Vec<&'static str> {
        let commands = vec![
            "move", "go", "jump", "attack", "interact", "use", "equip",
            "unequip", "cast", "talk", "trade", "inventory", "stats",
            "quests", "skill", "whisper", "say", "shout", "help", "quit",
        ];
        
        let input_lower = input.to_lowercase();
        
        commands
            .into_iter()
            .filter(|cmd| {
                // Simple similarity check
                let cmd_lower = cmd.to_lowercase();
                cmd_lower.starts_with(&input_lower) ||
                input_lower.starts_with(&cmd_lower) ||
                levenshtein_distance(&input_lower, &cmd_lower) <= 2
            })
            .take(3)
            .collect()
    }
}

/// Calculate Levenshtein distance between two strings
fn levenshtein_distance(a: &str, b: &str) -> usize {
    let a_len = a.chars().count();
    let b_len = b.chars().count();
    
    if a_len == 0 { return b_len; }
    if b_len == 0 { return a_len; }
    
    let mut matrix = vec![vec![0; b_len + 1]; a_len + 1];
    
    for i in 0..=a_len {
        matrix[i][0] = i;
    }
    for j in 0..=b_len {
        matrix[0][j] = j;
    }
    
    for (i, a_char) in a.chars().enumerate() {
        for (j, b_char) in b.chars().enumerate() {
            let cost = if a_char == b_char { 0 } else { 1 };
            
            matrix[i + 1][j + 1] = (
                matrix[i][j + 1] + 1,
                matrix[i + 1][j] + 1,
                matrix[i][j] + cost,
            ).into_iter().min().unwrap();
        }
    }
    
    matrix[a_len][b_len]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_move() {
        let (_, cmd) = parse_command("move north 10").unwrap();
        assert_eq!(cmd, GameCommand::Move {
            direction: Direction::North,
            distance: Some(10),
        });
    }

    #[test]
    fn test_parse_attack() {
        let (_, cmd) = parse_command("attack goblin").unwrap();
        assert_eq!(cmd, GameCommand::Attack {
            target: Some("goblin".to_string()),
        });
    }

    #[test]
    fn test_parse_inventory() {
        let (_, cmd) = parse_command("inv").unwrap();
        assert_eq!(cmd, GameCommand::Inventory);
    }

    #[test]
    fn test_parse_whisper() {
        let (_, cmd) = parse_command("/w player1 Hello there!").unwrap();
        assert_eq!(cmd, GameCommand::Whisper {
            player: "player1".to_string(),
            message: "Hello there!".to_string(),
        });
    }

    #[test]
    fn test_config_parser() {
        let config_str = r#"
            server_host = localhost
            server_port = 8080
            debug = true
        "#;
        
        let (_, config) = config::parse_config(config_str).unwrap();
        assert!(config.contains_key("server_host"));
        assert!(config.contains_key("server_port"));
    }

    #[test]
    fn test_expression_parser() {
        let (_, expr) = expression::parse_expression("1 + 2 * 3").unwrap();
        // Should parse as: 1 + (2 * 3)
        println!("Parsed: {:?}", expr);
    }

    #[test]
    fn test_levenshtein() {
        assert_eq!(levenshtein_distance("kitten", "sitting"), 3);
        assert_eq!(levenshtein_distance("move", "mve"), 1);
    }
}
