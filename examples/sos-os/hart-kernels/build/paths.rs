//! The paths a source of the kernels' names, each as the whole path from a package's name,
//! as the build's rules of spellings read them. `standards.md`, "Rules the build enforces".
//!
//! [`named`] reads the source's tokens twice. First its `use` declarations: each leaf of a
//! use tree is a path, and the name it binds, its last segment, the module before a `self`,
//! or the name after `as`, stands for that path in the rest of the file, as the language
//! has it. A leaf whose first segment is a name an earlier leaf bound is that leaf's path
//! and the rest. Then every other path: a run of names joined by `::`, begun where no `.`
//! or `::` comes before it, with a turbofish `::<...>` passed over. Its first segment, if
//! a leaf bound it, stands for the leaf's path. What [`named`] gives is every path whose
//! first segment, so resolved, is one of the `roots` it is handed: the packages a rule
//! reads. A glob's path ends in `*`.
//!
//! It reads text, not what the compiler resolves: a name a macro makes is not seen, and the
//! segments after a qualified path's `>`, as in `<T>::item`, are not joined to `T`'s path.
//! The rules that read these paths refuse such forms by their names where it matters.

use crate::tokens::Token;

/// A leaf of a use tree: its whole path, and the name it binds, if any.
struct Leaf<'s> {
    path: Vec<&'s str>,
    binds: Option<&'s str>,
}

/// Every path `tokens` names whose first segment is one of `roots`, or stands for a path
/// that begins with one, each written whole, segments joined by `::`, in the order they
/// come.
pub fn named(tokens: &[Token<'_>], roots: &[&str]) -> Vec<String> {
    let (leaves, rest) = uses(tokens);
    let mut found = Vec::new();
    let resolve = |path: &[&str]| -> Option<String> {
        let (first, after) = path.split_first()?;
        let whole: Vec<&str> = match leaves.iter().rev().find(|leaf| leaf.binds == Some(*first)) {
            Some(leaf) => leaf.path.iter().chain(after).copied().collect(),
            None => path.to_vec(),
        };
        let root = whole.first()?;
        roots.contains(root).then(|| whole.join("::"))
    };
    for leaf in &leaves {
        found.extend(resolve(&leaf.path));
    }
    for path in body_paths(&rest) {
        found.extend(resolve(&path));
    }
    found
}

/// The leaves of every `use` declaration in `tokens`, each resolved through those before
/// it, and every token that is not in one.
fn uses<'s>(tokens: &[Token<'s>]) -> (Vec<Leaf<'s>>, Vec<Token<'s>>) {
    let mut leaves: Vec<Leaf<'s>> = Vec::new();
    let mut rest = Vec::new();
    let mut left = tokens;
    while let Some((token, after)) = left.split_first() {
        if *token == Token::Name("use") {
            let mut found = Vec::new();
            left = tree(after, Vec::new(), &mut found);
            for mut leaf in found {
                let bound = leaf.path.split_first().and_then(|(first, after)| {
                    let by = leaves
                        .iter()
                        .rev()
                        .find(|each| each.binds == Some(*first))?;
                    Some(by.path.iter().chain(after).copied().collect::<Vec<_>>())
                });
                if let Some(path) = bound {
                    leaf.path = path;
                }
                leaves.push(leaf);
            }
        } else {
            rest.push(*token);
            left = after;
        }
    }
    (leaves, rest)
}

/// Reads one use tree from `tokens`, whose path so far is `prefix`, into `leaves`, and gives
/// back what follows it: a leaf, a glob, or a group in braces. A `;` ends the declaration.
fn tree<'s, 't>(
    mut tokens: &'t [Token<'s>],
    mut prefix: Vec<&'s str>,
    leaves: &mut Vec<Leaf<'s>>,
) -> &'t [Token<'s>] {
    loop {
        match tokens {
            [Token::Mark(':'), Token::Mark(':'), after @ ..] => tokens = after,
            [Token::Mark('*'), after @ ..] => {
                prefix.push("*");
                leaves.push(Leaf {
                    path: prefix,
                    binds: None,
                });
                return after;
            }
            [Token::Mark('{'), after @ ..] => {
                let mut inside = after;
                loop {
                    match inside {
                        [Token::Mark('}'), after @ ..] => return after,
                        [Token::Mark(','), after @ ..] => inside = after,
                        [] => return inside,
                        _ => inside = tree(inside, prefix.clone(), leaves),
                    }
                }
            }
            [Token::Name("self"), after @ ..] if !prefix.is_empty() => {
                let (binds, after) = alias(after, prefix.last().copied());
                leaves.push(Leaf {
                    path: prefix,
                    binds,
                });
                return after;
            }
            [Token::Name(name), Token::Mark(':'), Token::Mark(':'), after @ ..] => {
                prefix.push(name);
                tokens = after;
            }
            [Token::Name(name), after @ ..] => {
                prefix.push(name);
                let (binds, after) = alias(after, Some(*name));
                leaves.push(Leaf {
                    path: prefix,
                    binds,
                });
                return after;
            }
            [_, after @ ..] => return after,
            [] => return tokens,
        }
    }
}

/// The name a leaf binds: `as` and a name, `as _`, which binds none, or `name`, if no `as`
/// follows; and what follows.
fn alias<'s, 't>(
    tokens: &'t [Token<'s>],
    name: Option<&'s str>,
) -> (Option<&'s str>, &'t [Token<'s>]) {
    match tokens {
        [Token::Name("as"), Token::Name("_"), after @ ..] => (None, after),
        [Token::Name("as"), Token::Name(alias), after @ ..] => (Some(*alias), after),
        _ => (name, tokens),
    }
}

/// Every path in `tokens` outside the use declarations: a run of names joined by `::`, with
/// any turbofish passed over and the paths inside it read too. A path begins at a name with
/// no `.` before it, the name of a method or a field, and no `::` after a name or a `>`
/// before it, which would make it the rest of a path; a path that begins with `::` begins
/// at the name after it.
fn body_paths<'s>(tokens: &[Token<'s>]) -> Vec<Vec<&'s str>> {
    let mut paths = Vec::new();
    let mut before: [Option<Token<'s>>; 3] = [None, None, None];
    let mut left = tokens;
    while let Some((token, after)) = left.split_first() {
        let [two, one, last] = before;
        let rest_of_a_path = matches!(
            (two, one, last),
            (
                Some(Token::Name(_) | Token::Mark('>')),
                Some(Token::Mark(':')),
                Some(Token::Mark(':'))
            )
        );
        match token {
            Token::Name(first) if last != Some(Token::Mark('.')) && !rest_of_a_path => {
                let (path, after) = path_from(first, after, &mut paths);
                paths.push(path);
                before = [None, None, None];
                left = after;
            }
            _ => {
                before = [one, last, Some(*token)];
                left = after;
            }
        }
    }
    paths
}

/// The path that begins with `first`, the rest of it in `tokens`, and what follows it; the
/// paths inside a turbofish it passes over are put in `inside`.
fn path_from<'s, 't>(
    first: &'s str,
    mut tokens: &'t [Token<'s>],
    inside: &mut Vec<Vec<&'s str>>,
) -> (Vec<&'s str>, &'t [Token<'s>]) {
    let mut path = vec![first];
    loop {
        match tokens {
            [Token::Mark(':'), Token::Mark(':'), Token::Name(name), after @ ..] => {
                path.push(name);
                tokens = after;
            }
            [Token::Mark(':'), Token::Mark(':'), Token::Mark('<'), after @ ..] => {
                let past = past_generics(after);
                match past {
                    [Token::Mark(':'), Token::Mark(':'), Token::Name(_), ..] => {
                        let within = after.len().saturating_sub(past.len());
                        inside.extend(body_paths(after.get(..within).unwrap_or_default()));
                        tokens = past;
                    }
                    _ => return (path, tokens),
                }
            }
            _ => return (path, tokens),
        }
    }
}

/// What follows the generic arguments whose `<` has been read: past the `>` that closes
/// them.
fn past_generics<'s, 't>(mut tokens: &'t [Token<'s>]) -> &'t [Token<'s>] {
    let mut depth = 1usize;
    while let Some((token, after)) = tokens.split_first() {
        tokens = after;
        match token {
            Token::Mark('<') => depth = depth.saturating_add(1),
            Token::Mark('>') => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return tokens;
                }
            }
            _ => {}
        }
    }
    tokens
}
