# Changelog

## 1.4.1

The project moves to the `dbmv-tech` organization. No change to the app itself.

### Changed

- **Links point to `github.com/dbmv-tech/keyhold`.** README, privacy policy, the Windows installer,
  the recipient page, the release workflow and the code-signing notes now use the new address. The
  old address redirects.

## 1.4.0

The vault's filter finds folders, and the Windows vault moves out of AppData for the Microsoft Store.

### Changed

- **The vault's filter finds folders too.** Typing a folder's name shows the folder with everything
  in it, subfolders and records. In the list view, the records under it. Accents are ignored.
- **On Windows the vault moved to `%USERPROFILE%\.keyhold`.** The first time 1.4.0 opens, it moves
  the folders from `%LOCALAPPDATA%\Keyhold`. Close the earlier version first; do not go back to it
  afterwards, or it starts an empty vault in the old place. Linux and macOS do not change.
- **The Microsoft Store package asks for one restricted capability less** (`unvirtualizedResources`,
  which the Store denied).

## 1.3.1

The Microsoft Store package, accepted by Partner Center.

### Fixed

- **The Microsoft Store accepts the package.** Partner Center refused 1.3.0's MSIX because
  `keyhold.exe` was an application of its own with no Start menu entry, which the Store takes for a
  background app. The `keyhold` alias is now an extension of the one application the Start menu
  opens, and still runs `keyhold.exe`.
- **The macOS build gets a machine.** The release's macOS job ran on GitHub's arm64 runners, which
  twice found none free and cancelled the job, so the release never published. It now runs on an
  Intel runner; the app is still one universal binary for Apple Silicon and Intel.

## 1.3.0

Keyhold on the Microsoft Store and a notarized macOS app, files of a record in a clearer card, and a
copy that clears only what it copied.

### Added

- **A privacy policy.** `PRIVACY.md` says what Keyhold keeps, where, and that it collects nothing;
  the Microsoft Store listing links to it.

- **A package for the Microsoft Store.** Each release also builds `Keyhold.msix` (an artifact of the
  run, uploaded to Partner Center by hand; the Store signs it, so whoever installs from there sees no
  SmartScreen warning). It keeps the vault in the same `%LOCALAPPDATA%\Keyhold` as the installer,
  opens `keyhold://` links, and puts `keyhold` on the PATH through an execution alias. The build
  installs a test copy and runs `keyhold` through that alias. See
  `packaging/windows/msix/README.md`.

- **The macOS app is signed and notarized.** With the Developer ID of DBMV Tecnologia, and Apple's
  ticket stapled to it: it opens on the first try, without "Abrir mesmo assim" in Privacidade e
  Segurança.

### Changed

- **The files of a record are easier to tell apart and harder to lose.** Ajustes-style card with a
  divider and hover per file, an icon for the kind of file (keys and certificates get their own),
  the day it was added, a labelled "Baixar" button and the trash apart. Deleting asks first, and
  says it is for good: an attachment does not go to the trash.

- **Installed from the Store, the agent's command names `keyhold`.** Ajustes → Agente showed the
  path of the running program in `claude mcp add`; inside the Store's package that folder changes
  with every update and cannot be run from outside, so there it is the alias.

### Fixed

- **An expired copy only clears what it copied.** When the 45 seconds of a copied secret ran out,
  Keyhold overwrote the clipboard whatever was on it, and the page waited for its window to get
  focus back to do so: whatever had been copied in another program in the meantime was wiped, often
  right when coming back to Keyhold to paste it. Now the binary reads the clipboard, compares it
  with a SHA-256 of what was copied, and clears it only if they match, for the page and for
  `keyhold_copy` alike. When it cannot read the clipboard, it leaves it alone.

## 1.2.1

Renewing an expired AWS login from the vault that found out.

### Changed

- **An expired AWS login says so at the top of the vault, with "Renovar login".** Whatever request
  found out (the automatic sync, opening a record, a reveal or a copy), the AWS vault on screen shows
  one notice above the tree and the record, and the button opens the same renewal as Contas AWS. The
  list on screen stays while it is read again after renewing, and the automatic sync waits until
  then instead of failing every few minutes, which the tree's foot says in one line. Another AWS
  vault's expired login does not show here.

## 1.2.0

A Cofres tab and a carousel on Início, the agent's policy per vault, AWS vaults that open at once
from their last listing, and a note on any field.

### Added

- **A Cofres tab.** Every vault, with a filter by name, Todos, Favoritos, Locais and AWS, ordered by
  most opened or by name, and a star on each card to favourite it. Início no longer lists every
  vault: it shows a carousel of the favourites first and then the most opened, up to ten.
- **Vault cards with one layout.** The icon and the name at the top (one line, truncated), local or
  AWS under it (no region), then the counts and the state (the agent, or why the vault cannot be
  read) at the foot, always in the same place.
- **An AWS vault opens at once.** It draws its last listing and reads AWS three seconds later; a
  Sincronizar button sits on the tree, its foot says when the list was read and when the next read
  is, and a failed read keeps the list on screen with the reason. Ajustes → Contas AWS sets the
  interval (1, 5, 15 or 30 minutes, or only when opening; 5 by default, it was 1) and deletes a
  vault's saved list.
- **Copy an AWS parameter's path.** The path under a record's title in an AWS vault is a button:
  a click copies it, and a copy icon shows on hover.
- **A note on any field.** "Adicionar observação" in a field's menu. On the record, an info mark
  right after the field's name (after the ellipsis when the name is cut) shows it on hover, with the
  lines it was written with, and a click pins it. In an AWS
  vault it goes in the parameter's JSON with the rest of the field, so a record with a noted
  password is no longer a plain parameter.
- **Favourite vaults and how often each is opened**, kept per vault, sealed with the master key.
- **The agent's policy per vault.** In Ajustes → Agentes, a vault available to an assistant can ask
  every time (as before), let requests through for 1, 7 or 30 days, until a date, or for good. A
  release past its date asks again and says so. A request let through
  goes in the trail saying why nobody was asked, and changing the policy is in the trail too. A
  secret field is still never handed to an agent.
- **The last listing of an AWS vault is kept**, sealed with the master key in the vault file, so
  the tree can draw before AWS answers. It holds what the page was given (titles, folders, icons,
  the field shown in lists), never a secret value, and goes when the vault does or its connection
  changes.

### Changed

- **Revealing a secret to edit it shows it.** It used to come back masked and needed a second
  click.
- **Every list with actions per row lights up under the pointer**: key rotation (now also with
  dividers, like the list of vaults), default alerts, instances, both trails, a record's fields and
  the fields of the editor.

## 1.1.1

A footer on every page, and a spinner while a reveal or a copy waits for AWS.

### Changed

- **A footer on every page.** Keyhold's version and the link to its code on the left, the
  language on the right: on the first screens, the lock screen, every page of an open Keyhold and the
  page of a shared link. It sits after the content, at the end of the scroll, and a short page still
  has it at the bottom of the window. The language is chosen there, so Personalizar no longer has an
  Idioma section.
- **Revealing or copying a secret shows it is working.** In an AWS vault each reveal and copy is a
  fresh read and a trail event, so it can take a moment: the icon clicked turns into a spinner and
  holds still until the answer arrives, so a second click does not send a second request. After 10
  seconds without an answer the request is dropped and a toast says the connection is slow.

## 1.1.0

A one-time code instead of a token in the address, sealed secrets, an audit trail and shared links
for AWS vaults, and the whole of Keyhold in English as well as Portuguese.

### Security

- **The address no longer carries the session.** It carries a one-time code (30 seconds, one
  exchange), and the code never goes on a command line: Keyhold writes a small page into its state
  directory (`0600`) and hands the browser that page's path. The page trades the code for an
  `HttpOnly`, `SameSite=Strict` cookie named after the port and removes the code from the address
  before anything renders. Every API request also needs the `X-Keyhold` header and this origin.
- **A code used twice closes the session it opened**, and the tab says the address had already been
  used.
- **Unlocking replaces the session**, so a cookie a browser restored from disk opens nothing after
  the next unlock.
- **Opens on `keyhold.localhost`** when the system resolves it (and no `set-host` name exists), so
  the session cookie does not travel to other local servers on `127.0.0.1`.
- Nothing prints an address with a credential any more. `keyhold --present` opens the window.
- **The page never holds a secret it is not showing.** Opening a record sends its passwords, PINs,
  2FA seeds, answers and card numbers sealed; revealing or copying one asks the binary, which reads
  the record again (in AWS, a `GetParameter` of its own) and writes the trail line before handing
  the value over. The editor keeps a sealed secret unchanged unless it is revealed for editing or
  replaced, and cloning a record asks for its secrets the same way.
- **An AWS vault keeps an audit trail in its own account.** Every action on an AWS record goes to
  CloudWatch Logs, `/keyhold/audit/<first segment>`, in a stream named after the person (see
  `docs/AWS.md`). Revealing, copying, moving, deleting, downloading an attachment and copying to
  another vault wait for their event and do not happen when CloudWatch cannot be reached; viewing
  and saving queue theirs. An account without a trail is reported per boundary when a vault is
  listed, and the bucket tag `keyhold:audit=required` makes the trail mandatory.

### New

- **Atividade, on every record.** A tab with the record's own events: from the account's trail in
  an AWS vault (who is the person's Identity Center name, when is when AWS received it, 30 days and
  "Carregar mais"), from this computer's Trilha in a local vault.
- **The Trilha reads an AWS vault's trail.** Pick the source from the path in the top bar ("Este
  computador" or an AWS vault) and filter by person, action and period. Somebody without
  permission to read the whole trail is told so and pointed to each record's Atividade.
- **"sem trilha na AWS"** next to an AWS vault's name and on its records, when the account has no
  trail there, with the reason and "Tentar de novo".
- **Share a record with somebody outside.** "Compartilhar…" on a record. From an AWS vault, a link
  to a page in the vault's own bucket: valid for hours (never past the AWS session that signs it)
  or until first opened, with an optional generated opening password. The link's key never leaves
  its fragment, the bucket holds only ciphertext in two layers (what the page shows before
  "Revelar", and the fields), the page is the same bytes for every share and runs only its own
  script, and what it reports (opened, revealed, wrong password) becomes trail events. The record
  shows its open links and revokes them, every version deleted. From a local vault, a ZIP with
  AES-256 (WinZip AE-2) and a 24-character generated password, holding the record as .txt, .md or
  .html. The 2FA seed and attachments never go.
- **A hint when Keyhold opens on 127.0.0.1**, on Início, with the `set-host` command that gives it a
  name of its own. Dismissed on this machine.

### Fixed

- **A file or a shared link of a parameter on a customer key was refused by a bucket that pins the
  key.** Parameter Store reports the key as it was given (`alias/internal-parameters`), and Keyhold
  sent that text to S3; a bucket policy that allows only that key compares the header against ARNs,
  so it refused the upload and Keyhold blamed the role's permissions. The key now goes to S3 as its
  full ARN.
- **The longest approval windows were hidden.** Since the duration picker became a searchable list
  in 1.0.5, the list stopped at 288 px with its scrollbar hidden, so 12 h, 24 h, 7 days, 30 days and
  "Para sempre" sat below the fold with nothing to say they were there. Lists of this kind now show
  their scrollbar, and the approval's list is tall enough to show every window.

### Changed

- **Fewer, clearer approval windows, and 15 days.** The windows are now: just this once, while the
  assistant is open, 15 minutes, 1 hour, 8 hours, 24 hours, 7 days, 15 days, 30 days and for good.
  30 minutes, 2, 4 and 12 hours are gone.

## 1.0.6

Titles and folder names in an AWS vault rooted at a path.

### Fixed

- **An AWS vault rooted at a path showed parameter names instead of titles and folder names.** A
  role given one branch of an account cannot call `DescribeParameters`, which AWS only grants for
  the whole account, and that is where the titles and the folder labels were read from. They are
  now read from each parameter's own history when describe is refused, once per parameter and
  again only when it changes. The role needs `ssm:GetParameterHistory` on its branch.

## 1.0.5

AWS vaults that start at a path, for roles allowed only one branch of an account.

### New

- **Caminho na AWS** when making an AWS vault. Empty is the whole account, as before. A role that
  may only read one branch, such as `/shared`, could not open a vault at all, because the vault
  listed the account from `/`. With the path, the vault lists from there, shows what is under it
  as its top folders, and creates everything new inside it.
- The new vault dialog asks you to confirm that account, region, path and bucket do not change
  once the vault exists. Only its name and icon do.

### Changed

- Account and role are chosen in comboboxes with search, in Contas AWS and in the new vault
  dialog, which is also wider.
- An AWS vault that cannot be opened says why: an expired session, a path the role may not read,
  access denied or no answer, each with its own title. A refusal is no longer called "no answer".

### Fixed

- The lock in the rail empties clockwise, like the 2FA code's ring.

## 1.0.4

Pictures as icons in AWS vaults, vaults and icons listed by name, and a switch for the browser's
autocomplete in password fields.

### New

- **Ajustes, Campos de senha**: whether the browser may fill in and save a record's password and
  hidden fields. Off by default: those fields hide what is typed without being password fields,
  so the browser and its password manager leave them alone.

### Changed

- Vaults are listed by name on Início, in the vault switcher and in Ajustes, and the icon library
  by name in the picker and in Personalização.

### Fixed

- **A picture as the icon of a record in an AWS vault** was refused: a parameter holds 8 KB, and
  the picture alone took that. The parameter now gets a small copy, for whoever else opens the
  vault, with the picture's place in your icon library beside it, so on your machine the full
  picture is what shows. A record copied into AWS whose picture does not fit goes without it
  instead of failing.

## 1.0.3

Keyhold made your own: record types, an icon library, more icons and colours, in a new
Personalização screen.

### New

- **Personalização**, a new place on the rail beside Ajustes: appearance, record types, the icon
  library and the standard alerts. Ajustes keeps what decides how the vault is protected.
- **Record types are yours**: Login, Cartão, Chave SSH and Nota can be changed, reordered or
  removed, and new ones made, each with its icon and the fields a new record starts with.
- **An icon library**: a picture used as an icon is kept, sealed, to be used again on any record
  or vault. The icon picker has two tabs, the system's icons and your own.
- More than 270 icons to choose from, and fourteen colours instead of seven.
- "Editar cofre", beside the vault's name, changes its name, icon and colour without leaving the page.

### Changed

- Folders are picked by typing, in a searchable list, wherever something is moved or filed.
- In an AWS vault the tree and the record stand as skeletons while something is saved, created,
  moved or cloned, instead of showing the old state until AWS answers.
- Everything that can be clicked shows the pointer, menu items and options included.
- The countdown ring of a 2FA code runs clockwise.
- The AWS confirmation dialog can copy its link, to confirm in another browser.
- In the vault switcher the AWS mark is always at the end of the row, the check sits beside the
  name, and a long name is cut instead of pushing them out.

## 1.0.2

A security review of the whole project, and Windows starting on a machine that has nothing else
installed.

### Security

- **The approval dialog shows the exact command** an assistant wants to run with a secret, and the
  trail records it. A command can do anything with the value it receives, and the dialog now says
  so instead of promising the opposite.
- **A lasting yes is for one use and one program**: reading a field is not running a command with
  it, and a yes to `mysql` is not a yes to `sh`. Permissions are sealed to their record, so editing
  the file cannot point one at another record. "Todos os campos deste registro" starts unchecked.
  Existing permissions are dropped by this upgrade and asked again.
- A command run with a secret is stopped after five minutes or one megabyte of output, and no
  longer blocks Keyhold while it runs.
- Lock clocks, read logging, trash retention and what an assistant may read can only be changed
  with the vault open. A second factor cannot be replaced without a code from the current one,
  and wrong codes when turning it off count like wrong passwords.
- A question is only asked about a field that exists. Switching the integration off also ends
  connections that were already open. "Enquanto estiver aberto" is not offered for a process
  started by the system.
- A vault file asking for an absurd key derivation is refused instead of taking Keyhold down, a
  crash no longer writes a core file, and a trail line written at the instant of locking names
  nothing.
- `install.ps1` registered `keyhold://` behind PowerShell, where a crafted link could become a
  command. It now uses the same launcher as the installer, which ignores the link.
- Releases: build jobs only read the repository, actions are pinned to commits, npm install
  scripts are off, and every download comes with `SHA256SUMS.txt` and a build provenance
  attestation (`gh attestation verify`).

### Fixed

- **Windows**: Keyhold installed and then failed to start with "VCRUNTIME140.dll não foi
  encontrado" on a machine without the Visual C++ runtime. The runtime is now inside the
  executables, which also carry version information and the icon.
- **A lasting permission for a record in an AWS vault could not be saved**, so every request asked
  again.
- Attachments above about 1.5 MB were refused by the server before reaching the 25 MB limit.

## 1.0.1

Secrets used by coding assistants never show up in their conversation or in the commands they
write, and one approval answers a whole burst of requests.

### Security

- **A secret never reaches an assistant**, from a local vault or an AWS one, whatever the switch in
  Ajustes says. `keyhold_get` refuses passwords, PINs, cards and hidden fields without even asking;
  they are used through `keyhold_run`, in an environment variable (`MYSQL_PWD`, `PGPASSWORD`) or in
  a `{{secret}}` argument filled in at execution. A command that already carries the value is
  refused, and the value is erased from the output (plain, base64, URL and hex) before it goes
  back. Every MCP client receives these rules when it connects, and again with each search.

### New

- **A Windows installer**, `KeyholdSetup.exe`: per user, no administrator, Start menu entry,
  `keyhold://`, uninstallable. Every tag `v*` (or release published on GitHub) now builds the three
  downloads by itself and publishes the release with its changelog section.
- **Coding assistants reach AWS vaults** switched on for them in Ajustes → Agentes, with the same
  approval per field and the same trail as a local vault, through the AWS session open in Keyhold.
- **Renewing an expired AWS session from the vault**: the code and the AWS page come up right
  there, and the vault reloads once AWS says yes.
- Every button with only an icon names its action in a tooltip.
- **One question per burst**: requests from the same assistant for the same record come up in one
  dialog, and a lasting yes can cover every field of that record.

### Changed

- **The interface's words**, rewritten to one writing guide: no dashes or semicolons, dialog titles
  that state the action, destructive confirmations that name what is lost, errors that say what
  did not happen and what to do, and one vocabulary (excluir, remover, arquivar, descartar). A
  vault is now "arquivado", not "guardado". `npm run lint:copy` checks the mechanical rules.
- How long a yes lasts is picked in a searchable list, and the approval dialog no longer spills
  out of its frame.
- Lists in Ajustes (vaults, agents, the trail switch) are bordered rows with dividers and hover,
  easier to aim at on a wide screen.

## 1.0.0

Keyhold on Linux, macOS and Windows with downloads ready to install, names in AWS said before they
are sent, sessions that renew themselves, alerts on records, a password generator, and a tree
that moves and deletes several things at once.

### New

- **macOS and Windows.** Keyhold now runs on both, tested on every change alongside Linux. On
  macOS the installer makes `Keyhold.app`; on Windows `install.ps1` adds it to the Start menu.
  The agent talks through a per-user named pipe on Windows, and on both ends only a process of the
  same user is answered. `set-host` is still Linux and macOS only.
- **A new record is written on the page**, like an edit, with the templates (Login, Cartão…) on
  top and, in an AWS vault, the parameter name as you type.

- **"Pede atenção" explains itself**: the red dot opens what was found (compromised, change date
  passed, weak, repeated or old password) and what to do, with Editar and "Não está mais
  comprometido" right there.
- **Collapse or expand every folder** of a vault's tree with one button.
- **Alerts on a record.** A coloured band with an icon, a title and a line of text at the top of
  the record ("Não compartilhar com terceiros"), as many as needed, each with an × to take it off.
  Standard alerts live in Ajustes → Alertas, sealed under the master key; changing one changes
  every record using it, and a record keeps a copy for anywhere the standard one is unknown.
- **A password generator dialog.** Type (password or PIN), length, the four kinds of character,
  which symbols exactly, and avoiding look-alikes; the value can be edited by hand before it is
  used. Its default lives in Ajustes → Gerador de senhas, or "Salvar como padrão" in the dialog.
- **Widths you drag**: the vault's tree, and the column of field names in a record, kept by
  Keyhold across restarts. Double-click a handle to go back to the default.
- Text cut short in the tree and in field names shows whole in a tooltip.
- **Several items at once in the tree**: Ctrl (⌘) click and Shift click pick records and folders,
  and dragging them drops all of them on a folder or on the root. Folders can be dragged now too,
  local and AWS. In AWS, moving shows first every parameter name that changes, from and to, since
  each one is rewritten under its new name and loses its history; a folder holding a `String`
  parameter or attachments is refused whole.
  In the tree, Ctrl click picks instead of opening a new tab; the middle button still does that.
  The selection has an "Ações" menu: move to the root or a folder, copy, favourite, and delete
  (a picked folder goes with everything inside it, shown a shade lighter while picked).
- **Nova pasta** in the top bar (at the root, or inside the folder being shown), and a right-click on
  the tree's empty space to make a folder or a record at the root. A folder at the root could not
  be made at all before.

### Changed

- In an AWS vault, saving something that turns a lone password's plain value into Keyhold's JSON
  (an alert, an icon, notes, another field) asks first: applications reading the value stop
  understanding it.

### Fixed

- An AWS vault without a session shows as "Indisponível" on Início instead of "0 registros".
- The title in the record editor lines up with Pasta and Trocar até again; a hint under one field
  no longer pushes its neighbours down.

## 0.3.0

Copying between vaults, local and AWS alike, a vault's own icon, and Keyhold's own logo.

### New

- **Copiar para…** copies a whole vault, a folder or a few records into any vault and folder,
  including from a local vault to AWS Parameter Store and back. It never moves: the original stays
  until you decide, at the end, to delete it (a local original goes to the trash; an AWS original
  only after you type the vault's name, and only what arrived whole). Before writing, Keyhold
  checks the AWS session, the destination's keys and the attachments bucket; going to AWS, it lists
  the parameter names it will create and reminds you they are visible as metadata. A name already
  taken asks you, one by one, whether to rename, overwrite or skip. If something fails half way,
  "Continuar de onde parou" picks up without writing anything twice. Only the current version
  travels; the history stays with the original.
- **A vault's icon**: a lucide icon in a soft colour or a picture of your own, sealed with the
  vault's name, picked when creating the vault or in Ajustes → Cofres.
- **The AWS session in the rail**: when a sign-in is active, the rail shows how long until it
  expires, and renewing (with its code) happens right there.
- **Content width** in Ajustes → Aparência: the whole window, or centred at up to 1280 px.
- **Keyhold's own logo**, in the rail (following the theme), on the unlock screen, and as the app
  and browser icon.
- A `String` parameter holding a JSON object reads as one password field per key.
- **Names in AWS, said before they are sent.** An AWS folder takes any name ("Bancos (PJ)"): its
  path gets a clean segment (`/bancos-pj`) and the name lives on the folder's marker, the way a
  record's title lives in its description. Under a title or a folder name, "Na AWS: …" shows the
  parameter name being made, and "Editar nome" lets you write your own, with the field turning red
  on anything AWS refuses (space, accents, `: ; , + = [ ] ( )`).
- **Renaming in AWS.** Changing a record's title or a folder's name offers "Mudar o nome na AWS
  também", and each AWS vault decides whether it starts ticked (Ajustes → Cofres). Without it only
  the name in Keyhold changes; with it the parameter (or everything in the folder) moves to the new
  name and loses its history. A folder holding attachments or a `String` parameter keeps its path.
- **Skeletons while things load**: a vault opening, a new vault, a record being opened. An AWS
  vault no longer shows "empty" before its parameters arrive.
- **Abrir em nova guia** on everything that leads somewhere (the rail, vaults, folders, records,
  the path at the top, Ajustes), on right-click, Ctrl click or the middle button. A reload comes
  back to the same place.

- **AWS sessions renew themselves.** Keyhold now asks Identity Center for a refresh token and
  trades it for a new access token before the hour runs out, for as long as Identity Center's own
  session duration allows and only while Keyhold is unlocked. The rail shows "ativa" instead of a
  countdown. Logins made before this need one last "Renovar".
- When the program stops answering, the tab says so plainly and offers **Abrir o Keyhold**
  (through `keyhold://`, which the installer now registers) and **Tentar de novo**.

### Changed

- Ajustes shows one section at a time.
- A new AWS vault picks its account from cards, and says how to connect one when there is none.
- The rail has more room.

### Fixed

- **Auto-lock while the window is open.** Background checks the interface makes (for agent
  requests, and now the AWS session) counted as activity, so a visible window never locked from
  idleness. Only your own clicks and keys count now. As a consequence, an agent's request on its own
  no longer keeps the vault open.

## 0.2.0

A new interface, records without a type, and vaults that can live in AWS Parameter Store.

### New

- **A new interface, one shell for every screen.** A narrow rail (Início, Trilha, Instâncias,
  Ajustes, and the lock with its countdown), a top bar with the path and the search, and cards
  everywhere. Inside a vault the tree of folders and records stays on the left, as a tree or a
  flat list, with Favoritos and Atenção as filters and the trash at its foot. Grafite and Claro
  themes with four accent colours.
- **Início**: the vaults, recently opened records, favourites and what needs attention across every
  vault, and what agents have been doing.
- **Records have no type any more.** A record is a title, an icon, notes and the fields it needs, of
  fifteen kinds: text, multi-line text (visible or hidden), hidden field, password (with generator),
  PIN, 2FA code (shown live with its countdown), e-mail, name, phone, web address, address, date,
  security question and answer, and payment card. New records start empty, with templates (Login,
  Cartão, Chave SSH, Nota) that only add fields.
- **Icons**: a lucide icon in one of the interface's soft colours, or a picture of your own, sealed
  with the record. Nothing is fetched from the web.
- **Editing on the page**, beside the tree, with each field's own menu: show it under the title,
  make it the main action, change its kind, duplicate, remove. Dates are picked from a calendar in
  the interface's own look.
- **AWS Parameter Store vaults.** Sign in through IAM Identity Center from Keyhold itself, connect
  accounts with a role, and keep a vault in an account's Parameter Store: folders are the path,
  values are `SecureString` with KMS, attachments go to an S3 bucket you name, saves refuse to
  overwrite somebody else's change, and the session lives only in memory.
- **`set-host` with HTTPS.** `sudo keyhold set-host` gives Keyhold a local name in `/etc/hosts` and,
  with mkcert, a certificate for it. Port 7717 by default, and a bookmark opens Keyhold through the
  running instance.
- **Desktop knock**: an agent's request shows as a desktop notification when the Keyhold tab is not
  in front of you.

### Changed

- Records written by 0.1 open unchanged: their username and address become ordinary fields.
- The line under a title, and an agent's search, only use a field marked for the list or an e-mail
  or name, never just any text.
- For a 2FA field an agent receives the current code, never the secret behind it.
- CSV import recognises 2FA columns and Bitwarden's login columns, and imports unknown columns as
  hidden fields.
- Locking clears the clipboard immediately.
- Leaving an edit with unsaved changes, or closing a filled-in new record, asks first.

### Security

- `set-host` does everything in your home directory as you, never as root, so a symlink there
  cannot turn its file operations against the system; and it asks before installing mkcert's
  local authority, which browsers trust for every site.
- Spellcheck is off in secret fields, so a browser's cloud spellchecker never sees them.
- A secret revealed in one record can no longer appear in the next one opened.

### Not yet

- Coding assistants cannot reach AWS vaults.
- Records do not move between a local vault and an AWS vault.
- Selecting several records at once (bulk move and delete) from 0.1 is not back yet.

## 0.1.0

The first version: a local encrypted vault with folders, history, trash, attachments, health
checks, an audit trail, export and import, and a local agent surface over MCP.
