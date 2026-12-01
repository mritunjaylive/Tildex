# Heading 1

This is a paragraph with **bold**, _italic_, and ~~strikethrough~~ text.

## Heading 2

### Heading 3

---

## GFM Table

| Name      | Age | Role      |
|-----------|-----|-----------|
| Alice     | 30  | Developer |
| Bob       | 25  | Designer  |
| Charlie   | 35  | Manager   |

## Task List

- [x] Write the spec
- [x] Set up the project
- [ ] Implement Phase 1
- [ ] Write tests

## Code Block

```rust
fn main() {
    println!("Hello, Tildex!");
}
```

```javascript
const greet = (name) => `Hello, ${name}!`;
console.log(greet("World"));
```

## Blockquote

> "The best tool is the one you actually use."

## Footnote

Here is a footnote reference[^1].

[^1]: This is the footnote content.

## Autolink

Visit https://example.com for more info.

## XSS Test (should be sanitized)

<script>alert('xss')</script>

<img src="x" onerror="alert('xss')" alt="bad" />
