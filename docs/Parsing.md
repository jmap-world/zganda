# Parsing

How zganda turns bytes into typed values, and typed values back into bytes. Input is recognised
in full, once, at the edge where it enters (P4); it is accepted liberally and sent strictly, and
every tolerance is recorded (P10).

## Rules

1. **Grammars are written with `winnow`,** one combinator per rule of the standard, named after
   the rule, with the standard's section in its doc comment. No regular expression describes a
   grammar: a lexeme is a `take_while` over a predicate.
2. **Adopt before writing.** Where an established parser fits a format, the stage that needs the
   format proposes it, and it sits behind the same kind of edge function as a parser of ours.
3. **One public function per grammar.** It takes bytes and returns our own types. No type of the
   parsing library appears in a public signature: combinators are private to their module.
4. **A syntax error is a closed `enum` and a byte offset, and nothing from the input.** The
   library's own error types carry input, so they never leave the module.
5. **Bytes in, text later.** A wire grammar takes `&[u8]`. Where a grammar is defined over UTF-8,
   the parser checks UTF-8 at the point the grammar says so.
6. **A tolerance is part of the result.** A parser returns the value together with the list of
   tolerances it applied, each a closed `enum` with an offset. They are not collected in parser
   state, where a branch that records and then fails would leave its record behind.
7. **Every recursion has a depth argument, and every declared length is checked against a limit
   before the bytes are waited for.** No combinator library limits depth, and a stack overflow
   ends the process.
8. **A parser is total:** any bytes in, a value or an error out, with no panic, no hang and no
   unbounded allocation. Each grammar has a fuzz target that feeds it arbitrary bytes.
9. **Printing is written by hand,** in a pure module beside the parser, and is as strict as the
   parser is liberal. Two properties hold it to the parser: `parse(print(x)) == x` for every
   value the domain can build, and `print(parse(s))` is stable after one round for any input.

## Shape

```rust
/// `comment` (RFC 5322 §3.2.2). The depth is an argument, so nested input cannot reach the
/// end of the stack.
fn comment(depth: usize, input: &mut &[u8]) -> ModalResult<()> {
    if depth > MAX_COMMENT_DEPTH {
        return Err(ErrMode::Cut(ContextError::new()));
    }
    delimited(
        b'(',
        repeat::<_, _, (), _, _>(
            0..,
            alt((
                take_while(1.., is_ctext).void(),
                (b'\\', any).void(),
                |inner: &mut &[u8]| comment(depth.saturating_add(1), inner),
            )),
        ),
        b')',
    )
    .parse_next(input)
}

/// The edge: the only public function of the module.
///
/// # Errors
///
/// When the bytes are not an `addr-spec`.
pub fn parse_addr_spec(bytes: &[u8]) -> Result<Parsed<AddrSpec<'_>>, SyntaxError> {
    let (value, tolerances) = addr_spec.parse(bytes).map_err(SyntaxError::from)?;
    Ok(Parsed { value, tolerances })
}

/// A value and what was tolerated to read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parsed<T> {
    value: T,
    tolerances: Vec<Tolerance>,
}
```

## Not used

`nom`: no release in two years. `chumsky`: several times slower and no partial input; the stage
that builds the typed search query may propose it for that one grammar. Parser generators
(`pest`, `peg`, `lalrpop`): a second language, and `str` input only for the first two. Regular
expressions for any grammar.
