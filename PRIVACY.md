# Privacy policy

Keyhold is published by DBMV Tecnologia Ltda, including in the Microsoft Store as "Keyhold Vault".
This policy covers the program on every system and every way of installing it.

## In short

Keyhold collects nothing. It has no account, no server, no telemetry, no analytics, no crash
reports and no update check. DBMV Tecnologia never receives anything you keep in Keyhold, nor any
information about how you use it.

## What stays on your computer

- **The vault**: one file, encrypted with a key derived from your master password (Argon2id and
  AES-256-GCM). On Windows it is `%LOCALAPPDATA%\Keyhold\data\vault.db`; on Linux and macOS,
  `~/.local/share/keyhold/vault.db`. Without the master password or the recovery key the file is
  unreadable, and neither of them is stored anywhere. (If you choose to open the vault without a
  password, the key is kept in a file next to the vault instead, and Keyhold warns you of what that
  means when you choose it.)
- **Preferences** (language, theme, which vaults the agent may see), kept with the vault, and a
  short log of the launcher's last run, in the same Keyhold folder. The log holds no secret.
- **The key itself** exists only in memory while the vault is open and is wiped when it locks or
  Keyhold closes.

Uninstalling Keyhold does not delete the vault, so that reinstalling finds it again. Delete the
Keyhold folder to remove it.

## Network

Keyhold serves its own interface to your browser at `127.0.0.1`, on your computer only, and refuses
requests addressed to any other name. Everything that interface shows is inside the program; nothing
is fetched from the internet.

The only connection Keyhold makes to the outside is one you set up: an **AWS Parameter Store
vault**. That vault talks to Amazon Web Services directly, with the credentials you gave it, in the
AWS account and region you chose, and nowhere else. What AWS does with that data is governed by your
agreement with AWS.

## The clipboard and other programs

- Copying a password puts it on your system clipboard, and Keyhold clears it after a short time if it
  still holds what was copied.
- A coding assistant on the same computer (such as Claude Code, through `keyhold mcp`) can ask
  Keyhold for a secret. Every request is shown to you, naming the program that asked and the field
  it wants, and nothing is given without your approval. This connection is local (a socket or named
  pipe only your user account can open), and it is off until you turn it on.

## Children

Keyhold is a general-purpose tool and is not directed at children.

## Changes and contact

Changes to this policy are made in this file, and its history is public in the repository. Questions:
open an issue at https://github.com/danielbbarcelos/keyhold/issues.
