[![Build Actions Status](https://github.com/yantonov/dot/workflows/ci/badge.svg)](https://github.com/yantonov/dot/actions)

# Intro
Put configuration files (dot files) into the version control system.  
To use saved files just create symbolic links to them.  
This tool provides you with all the required automation by a single command.  

# Table of contents
1. [Mechanics](#mechanics)
2. [Installation](#installation)
3. [Windows specifics](#windows-specifics)
4. [Technical notes](#technical-notes)
5. [Inspired by](#inspired-by)
6. [Documentation index](docs/index.md)

## Mechanics
By default, `dot link` creates symlinks in `$HOME` to regular files in the
current directory and its subdirectories.

All commands, including dry runs, process only regular files in the source
tree. This includes hidden and executable files. They silently skip symlinks
(including links to files, links to directories and dangling links), named
pipes, sockets and devices. If a source entry is a symlink, `dot unlink`
leaves any existing target link for that entry in place.

Use `--source` and `--target` to override the current directory and `$HOME`.
You only need to set `$HOME` if you omit `--target`.
Both `dot link` and `dot --dry-run link` reject source and target paths that
resolve to the same directory. They also reject a target inside the source
to prevent processing newly created links as source files. The source can
still be inside the target, as when linking from `$HOME/dotfiles` to `$HOME`.

On Linux, macOS and Windows (Git Bash), filenames and directory paths can
include spaces and Unicode characters, including emoji. Quote paths that
contain spaces, for example `dot --source "./設定 files" --target "$HOME" link`.
The filesystem’s naming restrictions still apply. For names outside Unicode,
`dot list` and `dot backup list` may display replacement characters (�).
Two different names can therefore look identical in a listing.

If a symlink resolves to the corresponding source file, `dot check` accepts it
and `dot link` leaves it unchanged without creating a backup. This includes
relative links and chains of symlinks. `dot unlink` replaces only the target
symlink with a regular copy of the source file. It prepares the copy first,
then renames it over the symlink. If copying fails, the symlink stays in place.

If the temporary path for a symlink or its capability probe is already
occupied, `dot link` reports an error and leaves that entry untouched.

Before replacing an existing target file, `dot link` backs up its contents.
If the target is a dangling symlink (its destination is missing), `dot link`
replaces it without saving the old link or its destination path.

For each source file, `dot backup remove` looks in the corresponding target
directory for names matching `<filename>.bak.YYYY-MM-DD_HH-MM-SS`. It removes
matching files and symlinks even if another tool created them. Preview the
removal with `dot --dry-run backup remove`.

No specific layout (directory structure) or additional configuration files are required, just run the program inside the directory which contains your dot files.

```
dot link
```

Use `--dry-run` with `link`, `unlink`, or `backup remove` to preview the changes
`dot` would attempt without modifying the filesystem.

```
dot --dry-run link
```

A successful dry run does not guarantee that the command will succeed.
Permissions, conflicting paths or insufficient disk space can still prevent
`dot` from making the changes.

Listings, verbose messages and dry-run plans go to stdout. Errors go to stderr.
If a directory cannot be read, `dot` reports the error, continues with other
accessible files and exits with a nonzero status. Backup commands treat a
missing target subdirectory as having no backups.

## Installation

### Automatic
You can use this snippet to install dot binary into ${HOME}/.local/bin/
```bash
    sh -c '
    set -eu
    tmp="$(mktemp)"
    curl -fsSL "https://raw.githubusercontent.com/yantonov/dot/master/bin/install/install.sh" -o "$tmp"
    sh "$tmp"
    rm -f "$tmp"
    '
```
The script is downloaded to a file and only then run: piping curl straight into a
shell hides a failed download behind an empty, silently "successful" script.

`install.sh` resolves the latest published release and fetches the actual
download script from that same release tag (not from master), so the two can
never drift apart. A specific release can be installed instead with
`DOT_VERSION`, e.g. `DOT_VERSION=<tag> sh "$tmp"`.

### Manual
1. Put the binary ([latest release](https://github.com/yantonov/dot/releases/latest)) under PATH
2. Use it from any directory (from your git repository or any other folder)

## Windows specifics
Creating symlinks on Windows needs either Developer Mode or the
`SeCreateSymbolicLinkPrivilege` privilege; running as an administrator is not
the requirement. See [docs/windows.md](docs/windows.md).

## Technical notes
1. This implementation supports the simplest scenario to create symlinks, restore a regular file, and creating backup files before any symlink is introduced.
2. The composition of settings for different operation systems/platforms/devices can be done manually.  
[common unix settings](https://github.com/yantonov/sh/tree/master/nix/dotfiles)  
[ubuntu settings](https://github.com/yantonov/sh/tree/master/ubuntu/dotfiles)  
[mac settings](https://github.com/yantonov/sh/tree/master/mac/dotfiles)  
Corresponding settings can be versioned in separate directories as you like and after that, you can call this tool manually from the selected directories.
3. Links will be created only for files not for directories, all missing parent directories will be created.
[nested directory example](https://github.com/yantonov/lein-conf/tree/master/dotfiles)  
Run the tool inside the dotfiles directory.
4. There is no goal to reimplement inside this tool some functionality of the version control system (to add/remove tracked files, checking changes, etc), or ansible (to distribute files across multiple devices/instances).
5. You can try to use this tool for system files (/etc/something) using --target parameter if you have corresponding permissions to write to the target directory.
6. There is no intent to introduce extensive configuration settings,  
because in that case, it's easier to use a generic programming language and implement all required functionality using it.  
There is no profit to have just another indirection level for coping files, creating symbolic links, etc.

## Inspired by
1. [missing-semester-course](https://github.com/missing-semester/missing-semester/blob/master/_2019/dotfiles.md)
2. [dotfiler](https://github.com/svetlyak40wt/dotfiler)
3. [homesick](https://github.com/technicalpickles/homesick)
4. [dotfiles.github](https://dotfiles.github.io/) a collection of different tools
5. [atlassian.dotfiles bare git repo](https://www.atlassian.com/git/tutorials/dotfiles)  
nice, but it is hard to use dotfiles that are splitted into different repositories
6. [stow](https://www.gnu.org/software/stow/)  
excellent, but  
a) I found it too late;  
b) there is no backup functionality;  
c) I wanted an interface that as simple as possible to cover the default case;  
d) stow has a little bit different ideology, for example about [tree-folding](https://www.gnu.org/software/stow/manual/stow.html#Tree-folding).  
Why tree-folding (symlinks for the directory) is not implemented within this tool:  
the common and specific settings like overrides\extensions\customizations can be stored in different directories\repositories while they are using the same directory structure.  
In that case we have more than one target directory (with the base settings, with overrides\extensions) and that's why it's not possible to figure out what target directory should be used for the symbolic link.
7. [lndir](https://linux.die.net/man/1/lndir) cannot handle relative directories, user experience is not so nice (not informative errors)  
8. [chezmoi](https://github.com/twpayne/chezmoi) too complicated for such trivial task, for multiple machines it's easier to have different folders (extract different parts and link it separately), than to have templates and code inside it (because it's hard to support files with multiple conditional statements inside it for different platforms).  
9. [dotbot](https://github.com/anishathalye/dotbot) too complicated + config is required  

Thanks to all of these projects for the idea!
