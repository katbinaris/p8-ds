"""The Rust text behind a part, cut from its file by the `file#symbol` of the inventory.
It relies on rustfmt: an item ends at the first closing line with the indent it started at."""
import re

def _end(lines, start, indent):
    first = lines[start].rstrip()
    if first.endswith(";") or (first.endswith("}") and "{" in first):
        return start
    for i in range(start + 1, len(lines)):
        if re.fullmatch(indent + r"[)\]}]+;?", lines[i].rstrip()):
            return i
    return start

def item(text, symbol):
    """The declarations of `symbol` and its `impl` blocks, each with its doc comment."""
    name = re.escape(symbol)
    head = re.compile(rf"( *)(?:(?:pub(?:\([^)]*\))? )?(?:const |async |unsafe )?(?:fn|struct|enum|const|static|type|trait) {name}\b"
                      rf"|impl(?:<[^>]*>)? (?:[\w:<>']+ for )?{name}\b)")
    lines, found, done = text.splitlines(), [], -1
    for i, line in enumerate(lines):
        match = head.match(line)
        if not match or i <= done:
            continue
        start = i
        while start and lines[start - 1].strip().startswith(("///", "#[")):
            start -= 1
        done = _end(lines, i, match[1])
        found.append("\n".join(x.removeprefix(match[1]) for x in lines[start:done + 1]))
    return "\n\n".join(found)
