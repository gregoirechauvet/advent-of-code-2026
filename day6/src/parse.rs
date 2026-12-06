use std::collections::HashMap;
use std::fmt::Formatter;

#[derive(Debug)]
pub enum ParseError {
    BadInput(String),
    ParseIntError(String),
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::BadInput(value) => write!(f, "bad input: {value}"),
            ParseError::ParseIntError(value) => write!(f, "cannot parse integer: {value}"),
        }
    }
}

impl std::error::Error for ParseError {}

pub fn parse_manual(manual: &str) -> Result<HashMap<usize, Vec<usize>>, ParseError> {
    let mut graph: HashMap<usize, Vec<usize>> = HashMap::new();

    for line in manual.lines() {
        let (raw_source, raw_related) = match line.split_once('-') {
            Some(x) => x,
            None => {
                return Err(ParseError::BadInput(line.to_owned()));
            }
        };

        let source = raw_source
            .parse::<usize>()
            .map_err(|_| ParseError::ParseIntError(raw_source.to_owned()))?;
        let related: Vec<usize> = raw_related
            .split(',')
            .map(|x| {
                x.parse::<usize>()
                    .map_err(|_| ParseError::ParseIntError(x.to_owned()))
            })
            .collect::<Result<_, ParseError>>()?;

        let source_node = graph.entry(source).or_default();
        source_node.extend(&related);

        for light in related {
            let node = graph.entry(light).or_default();
            node.push(source);
        }
    }

    Ok(graph)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compute() {
        let manual = include_str!("./fixtures/manual.txt");
        let graph = parse_manual(manual.trim()).unwrap();

        let expected: HashMap<usize, Vec<usize>> = HashMap::from([
            (7, vec![8, 5]),
            (6, vec![9, 8, 1, 5]),
            (1, vec![4, 6, 3]),
            (5, vec![7, 6, 2]),
            (9, vec![6, 2, 4]),
            (3, vec![1, 8]),
            (8, vec![7, 6, 3]),
            (2, vec![5, 9]),
            (4, vec![1, 9]),
        ]);

        assert_eq!(graph, expected);
    }
}
