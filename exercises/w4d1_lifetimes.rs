fn test_lifetime() {
    fn longer<'a>(left: &'a str, right: &'a str) -> &'a str {
        if left.len() >= right.len() {
            left
        } else {
            right
        }
    }

    let left = String::from("Stone");
    {
        let right = String::from("Air");
        let result = longer(&left, &right);
        println!("{result}"); // Обидва вхідні значення ще доступні.
    }

    println!("{}", left);
}

#[test]
fn test_lifetime_struct() {
    struct MapView<'a> {
        source: &'a str,
    }

    impl<'a> MapView<'a> {
        fn new(source: &'a str) -> Self {
            Self { source }
        }

        fn first_line(&self) -> &str {
            self.source.lines().next().unwrap_or("")
        }

        fn source(&self) -> &'a str {
            self.source
        }
    }

    let text = String::from("SSS\nDAD");
    let view = MapView::new(&text);
    assert_eq!(view.first_line(), "SSS");
    assert_eq!(view.source(), text.as_str());
}

fn default_name() -> &'static str {
    "Stone"
}

fn first_word(text: &str) -> Option<&str> {
    text.split_whitespace().next()
}

fn longer_text<'a>(left: &'a str, right: &'a str) -> &'a str {
    if left.len() >= right.len() {
        left
    } else {
        right
    }
}

fn main() {
    println!("{}", default_name());

    println!("{}", first_word("test sdf").unwrap());

    test_lifetime();

    println!("{}", longer_text("ttttttttt", "ffff"));
}
