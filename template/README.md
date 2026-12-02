# ludo-template

A starter template for [ludo](https://github.com/tehbilly/ludo), a Lua-powered dotfile manager.

This template gives you a minimal working `ludo` setup out of the box: shell aliases and a git config, each deployed to
the right place on your system. Mean to be used as a starting point for managing your own dotfiles.

## Using `ludo`

This repo is meant to be used by `ludo` when running `ludo init /some/path` where `/some/path` either don't exist or is
an empty directory.

## Using `cargo-generate`

You can also use [cargo-generate](https://github.com/cargo-generate/cargo-generate) to manually generate a repository.

```sh
cargo generate tehbilly/ludo-template
```

## What you get

```
config.lua        # Defines what files ludo manages
local.lua         # Tells ludo which modules to activate on this machine: do not commit
git/gitconfig     # Your .gitconfig, deployed as a template
shell/aliases     # Common shell aliases, deployed as a symlink
```

## Next steps

Check out [ludo](https://github.com/tehbilly/ludo) for more information on where to go from here. it to `~/.gitconfig`
