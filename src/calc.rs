//! A small calculator for the Tools menu. Plain arithmetic, no functions: the phone's quick calculator does the same.

/// Evaluate a sum. Supports + - * / % ( ), decimals, and a leading minus.
pub fn eval(text: &str) -> Option<f64> {
    let mut p = P { s: text.chars().filter(|c| !c.is_whitespace()).collect(), i: 0 };
    let v = p.expr()?;
    (p.i == p.s.len() && v.is_finite()).then_some(v)
}

struct P {
    s: Vec<char>,
    i: usize,
}

impl P {
    fn peek(&self) -> Option<char> {
        self.s.get(self.i).copied()
    }

    fn expr(&mut self) -> Option<f64> {
        let mut v = self.term()?;
        loop {
            match self.peek() {
                Some('+') => {
                    self.i += 1;
                    v += self.term()?;
                }
                Some('-') => {
                    self.i += 1;
                    v -= self.term()?;
                }
                _ => return Some(v),
            }
        }
    }

    fn term(&mut self) -> Option<f64> {
        let mut v = self.factor()?;
        loop {
            match self.peek() {
                Some('*') => {
                    self.i += 1;
                    v *= self.factor()?;
                }
                Some('/') => {
                    self.i += 1;
                    let d = self.factor()?;
                    if d == 0.0 {
                        return None;
                    }
                    v /= d;
                }
                Some('%') => {
                    self.i += 1;
                    let d = self.factor()?;
                    if d == 0.0 {
                        return None;
                    }
                    v %= d;
                }
                _ => return Some(v),
            }
        }
    }

    fn factor(&mut self) -> Option<f64> {
        match self.peek()? {
            '-' => {
                self.i += 1;
                Some(-self.factor()?)
            }
            '+' => {
                self.i += 1;
                self.factor()
            }
            '(' => {
                self.i += 1;
                let v = self.expr()?;
                if self.peek()? != ')' {
                    return None;
                }
                self.i += 1;
                Some(v)
            }
            c if c.is_ascii_digit() || c == '.' => {
                let start = self.i;
                while matches!(self.peek(), Some(c) if c.is_ascii_digit() || c == '.') {
                    self.i += 1;
                }
                self.s[start..self.i].iter().collect::<String>().parse::<f64>().ok()
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::eval;

    #[test]
    fn hitung() {
        assert_eq!(eval("(12+8)*3"), Some(60.0));
        assert_eq!(eval("7/2"), Some(3.5));
        assert_eq!(eval("-4+1"), Some(-3.0));
        assert_eq!(eval("2+"), None);
        assert_eq!(eval("8/0"), None);
        assert_eq!(eval("12 apples"), None);
    }
}
