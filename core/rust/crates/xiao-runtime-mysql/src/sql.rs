//! Small allow-list grammar. SQL is trusted structure; data goes through bind only.
use crate::{Budget, Error, Result};
use xiao_runtime_db::{CHECK_BYTES, MAX_PARAMS, MAX_SQL};

#[derive(PartialEq, Eq, Clone, Copy)]
/// Result mode predicted by the accepted SQL statement class.
pub(crate) enum Kind {
    Select,
    Write,
}

/// Cursor over the SQL template that tracks positional parameters.
struct Parser<'a, 'b, 'c> {
    input: &'a [u8],
    params: usize,
    budget: &'b mut Budget<'c>,
}

impl Parser<'_, '_, '_> {
    /// Skip leading ASCII whitespace before the next SQL token.
    fn space(&mut self) -> Result<()> {
        self.budget.check()?;
        while let Some(chunk) = self.input.get(..CHECK_BYTES) {
            self.budget.check()?;
            let trimmed = chunk.trim_ascii_start();
            self.input = &self.input[chunk.len() - trimmed.len()..];
            if !trimmed.is_empty() {
                return Ok(());
            }
        }
        self.input = self.input.trim_ascii_start();
        Ok(())
    }

    /// Consume a matching keyword or symbol at a valid token boundary.
    fn eat(&mut self, word: &[u8]) -> Result<bool> {
        self.space()?;
        let Some(part) = self.input.get(..word.len()) else {
            return Ok(false);
        };
        if !part.eq_ignore_ascii_case(word)
            || (word[0].is_ascii_alphabetic() && self.input.get(word.len()).is_some_and(identifier))
        {
            return Ok(false);
        }
        self.input = &self.input[word.len()..];
        Ok(true)
    }

    /// Require the next grammar token or reject the template as unsupported.
    fn need(&mut self, word: &[u8]) -> Result<()> {
        self.eat(word)?.then_some(()).ok_or(Error::Unsupported)
    }

    /// Consume a bounded ASCII identifier with optional backtick quoting.
    fn name(&mut self) -> Result<()> {
        self.space()?;
        let quoted = self.input.starts_with(b"`");
        if quoted {
            self.input = &self.input[1..];
        }
        let n = self
            .input
            .iter()
            .take(65)
            .take_while(|b| identifier(b))
            .count();
        if !(1..=64).contains(&n) || self.input[0].is_ascii_digit() {
            return Err(Error::Syntax);
        }
        self.input = &self.input[n..];
        if quoted {
            self.input = self.input.strip_prefix(b"`").ok_or(Error::Syntax)?;
        }
        Ok(())
    }

    /// Consume a parameter marker or an allowed literal and update the parameter count.
    fn value(&mut self) -> Result<()> {
        if self.eat(b"?")? {
            self.params += 1;
            if self.params > MAX_PARAMS {
                return Err(Error::Limit);
            }
        } else if self.eat(b"'")? {
            // SQL doubled single quotes only. Backslash escapes depend on sql_mode.
            loop {
                let chunk = self.input.get(..CHECK_BYTES).unwrap_or(self.input);
                if let Some(n) = chunk.iter().position(|&b| b == b'\'') {
                    self.input = &self.input[n + 1..];
                } else {
                    if chunk.is_empty() {
                        return Err(Error::Syntax);
                    }
                    self.input = &self.input[chunk.len()..];
                    self.budget.check()?;
                    continue;
                }
                if !self.input.starts_with(b"'") {
                    break;
                }
                self.input = &self.input[1..];
            }
        } else if !self.eat(b"NULL")? {
            let n = self
                .input
                .iter()
                .take(21)
                .take_while(|b| b.is_ascii_digit())
                .count();
            if !(1..=20).contains(&n) {
                return Err(Error::Syntax);
            }
            self.input = &self.input[n..];
        }
        Ok(())
    }

    /// Parse an optional conjunction of supported column comparisons.
    fn filter(&mut self) -> Result<()> {
        if self.eat(b"WHERE")? {
            loop {
                self.name()?;
                self.comparison()?;
                self.value()?;
                if !self.eat(b"AND")? {
                    break;
                }
            }
        }
        Ok(())
    }

    /// Consume an admitted comparison from longest to shortest where prefixes overlap.
    fn comparison(&mut self) -> Result<()> {
        for op in ["=", "<>", "<=", ">=", "<", ">"] {
            if self.eat(op.as_bytes())? {
                return Ok(());
            }
        }
        Err(Error::Unsupported)
    }
}

/// Report whether a byte is allowed inside a restricted SQL identifier.
fn identifier(b: &u8) -> bool {
    b.is_ascii_alphanumeric() || *b == b'_'
}

/// Validate one template and return its expected result mode and parameter count.
pub(crate) fn validate_checked(sql: &str, budget: &mut Budget<'_>) -> Result<(Kind, usize)> {
    if sql.is_empty() || sql.len() > MAX_SQL {
        return Err(Error::Limit);
    }
    let mut previous = 0;
    for chunk in sql.as_bytes().chunks(CHECK_BYTES) {
        budget.check_host()?;
        for &byte in chunk {
            if matches!(byte, b'\0' | b';' | b'#' | b'\\' | b'\r' | b'\n')
                || matches!((previous, byte), (b'/', b'*') | (b'*', b'/') | (b'-', b'-'))
            {
                return Err(Error::Unsupported);
            }
            previous = byte;
        }
    }
    let mut p = Parser {
        input: sql.as_bytes(),
        params: 0,
        budget,
    };
    let kind = if p.eat(b"SELECT")? {
        loop {
            p.space()?;
            if matches!(p.input.first(), Some(b'?' | b'\'' | b'0'..=b'9')) {
                p.value()?;
            } else {
                p.name()?;
            }
            if p.eat(b"AS")? {
                p.name()?;
            }
            if !p.eat(b",")? {
                break;
            }
        }
        if p.eat(b"FROM")? {
            p.name()?;
        }
        p.filter()?;
        if p.eat(b"ORDER")? {
            p.need(b"BY")?;
            p.name()?;
            if !p.eat(b"ASC")? {
                p.eat(b"DESC")?;
            }
        }
        if p.eat(b"LIMIT")? {
            p.value()?;
        }
        Kind::Select
    } else if p.eat(b"INSERT")? {
        p.need(b"INTO")?;
        p.name()?;
        p.need(b"(")?;
        p.name()?;
        while p.eat(b",")? {
            p.name()?;
        }
        p.need(b")")?;
        p.need(b"VALUES")?;
        p.need(b"(")?;
        p.value()?;
        while p.eat(b",")? {
            p.value()?;
        }
        p.need(b")")?;
        Kind::Write
    } else {
        if p.eat(b"UPDATE")? {
            p.name()?;
            p.need(b"SET")?;
            loop {
                p.name()?;
                p.need(b"=")?;
                p.value()?;
                if !p.eat(b",")? {
                    break;
                }
            }
        } else {
            p.need(b"DELETE")?;
            p.need(b"FROM")?;
            p.name()?;
        }
        p.filter()?;
        Kind::Write
    };
    p.space()?;
    if !p.input.is_empty() {
        return Err(Error::Unsupported);
    }
    Ok((kind, p.params))
}

#[test]
/// Exercise supported templates, quoted parameter markers and SQL size and grammar limits.
fn grammar_and_bounds() {
    let validate = |sql: &str| validate_checked(sql, &mut Budget::new(&mut || Ok(())));
    for (sql, n) in [
        ("SELECT '?', 'a''?', ?", 1),
        ("SELECT `id` FROM t WHERE id=? ORDER BY id LIMIT 5", 1),
        ("insert into t (a,b) values (?, ?)", 2),
        ("UPDATE t SET a=? WHERE id=?", 2),
        ("DELETE FROM t WHERE a=1", 0),
    ] {
        assert_eq!(validate(sql).unwrap().1, n);
    }
    for sql in [
        "SELECT a; DELETE FROM t",
        "SELECT /*x*/ ?",
        "SELECT 1 INTO OUTFILE 'x'",
        "SELECT sleep(1)",
        "SELECT a FROM ?",
        "SELECT ? --x",
        "SELECT 1#x",
        "SELECT @@a",
        "CALL x()",
        "SET x=1",
        "COMMIT",
        "SELECT '",
    ] {
        assert!(validate(sql).is_err());
    }
    let sql = format!("SELECT ?{}", " ".repeat(65528));
    assert!(validate(&sql).is_ok());
    assert!(matches!(validate(&(sql + " ")), Err(Error::Limit)));
    for n in [256, 257] {
        assert_eq!(
            validate(&format!("SELECT {}", vec!["?"; n].join(","))).is_ok(),
            n == 256
        );
    }
}
