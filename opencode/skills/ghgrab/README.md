# ghgrab

A skill for reading other GitHub repositories without cloning them. The
[ghgrab](https://github.com/abhixdd/ghgrab) binary lists and downloads the
files; the skill says how an agent runs it and what to watch for. This tool has
no Rust of its own. `mise.toml` pins `ghgrab`.

| Part | Does |
| --- | --- |
| `ghgrab agent tree <URL>` | Lists every file and folder under a repository, folder or ref as JSON. |
| `ghgrab agent download <URL> <path>...` | Downloads named files, a `--subtree` or the whole `--repo`. |
| `skills/ghgrab` | How an agent runs those two commands, where it keeps the files, and how it reads and cites them. |

Downloads go to `~/.local/state/work-tools/ghgrab/<owner>/<repo>/<ref>/`. Code
from a private repository is Confidential; keep it out of Git.

Known ghgrab 2.3.1 behaviour the skill works around:

- `download` puts every file in one folder, so two files with the same name
  overwrite each other and both are still reported as downloaded.
- `tree` on the root of a very large repository runs for minutes.
