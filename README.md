# textf

`textf` is a simple text file formatter.

### Features

The formatter provides control over line ending, removing trailing spaces, and
adding a final newline. The default formatting depends on the file extension.

It can format a single file or directory, including recursively. While format
the directory, you can set a file filter by extensions.

### Usage

```
textf [-h | --help] [-v | --version]
```

```
textf <path> [(-e | --ext) <extensions>] [-r | --recursive] [--eol <style>]
             [--trim | --no-trim] [--newline | --no-newline]
```

### Project Context

The main goal of this program is to introduce and explore Rust by the author.
Therefore, the code here is almost entirely hand-written and sometimes 
intentionally deviates from some generally accepted rules and conventions.
