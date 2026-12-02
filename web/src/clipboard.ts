/**
 * Handing a secret to the clipboard, and taking it back.
 *
 * A copy is the one moment keyhold puts a plaintext secret somewhere it does not control, so it
 * leaves it there for a deadline and then takes it back. Taking it back is the delicate part:
 *
 *  - **Only what is still ours.** By the deadline the person has often copied something else, in
 *    this page or in another program. Overwriting that would wipe *their* clipboard. So nothing is
 *    overwritten blind: the binary reads the system clipboard, compares it with a SHA-256 of what we
 *    copied, and clears it only when they match. Only the fingerprint is kept until then.
 *  - **The window is usually not focused when the timer fires.** Browsers refuse clipboard access
 *    from a document that is not focused, which is why the check runs in the binary rather than
 *    here. When the binary cannot read the clipboard (no tool for it, or the page is served to
 *    another machine), the page falls back to reading it itself when it has focus, and still only
 *    clears a match. If neither can read it, it is left alone.
 *  - **The hand-off outlives whoever started it.** The row holding the copy button is often gone
 *    before the timer fires, so this lives at module scope — one hand-off at a time for the whole
 *    page, because there is only one clipboard. A copy made inside this page cancels it.
 *
 * It is still best effort, and the interface says so rather than promising more: the operating
 * system may keep a clipboard history that no page can reach.
 */

import { api } from './api'

interface Handoff {
  timer: number
  /** SHA-256 of what was copied, once it is known; never the value itself. */
  copied: Promise<string | null>
  onCleared: () => void
  release: () => void
}

let current: Handoff | null = null

/** End a hand-off exactly once, whatever ended it, without touching the clipboard. */
function settle(handoff: Handoff | null): void {
  if (!handoff || current !== handoff) {
    return
  }

  current = null
  handoff.release()
  handoff.onCleared()
}

/** The text as the clipboard tools hand it back: line endings and a trailing newline evened out. */
function even(text: string): string {
  return text.replace(/\r\n/g, '\n').replace(/\n+$/, '')
}

/** SHA-256 in hex, matching `clipboard::fingerprint` in the binary. */
async function fingerprint(text: string): Promise<string | null> {
  if (!crypto?.subtle) return null

  const digest = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(even(text)))

  return [...new Uint8Array(digest)].map((byte) => byte.toString(16).padStart(2, '0')).join('')
}

/** The page's own check, when the binary cannot read the clipboard: needs focus and permission. */
async function clearHereIfStill(copied: string): Promise<void> {
  if (!document.hasFocus()) return

  let now: string
  try {
    now = await navigator.clipboard.readText()
  } catch {
    // Not allowed to read it, so not allowed to assume it is still ours.
    return
  }

  if ((await fingerprint(now)) !== copied) return

  try {
    await navigator.clipboard.writeText('')
  } catch {
    await navigator.clipboard.writeText(' ').catch(() => undefined)
  }
}

/** Take the copy back if, and only if, it is still what the clipboard holds. */
async function clearIfStill(copied: string | null): Promise<void> {
  if (!copied) return

  const answer = await api.clearClipboard(copied).catch(() => null)

  if (answer && (answer.result === 'cleared' || answer.result === 'changed')) return

  await clearHereIfStill(copied)
}

/**
 * Copy `value`, and clear it after `seconds`.
 *
 * `value` may still be on its way: a secret is fetched from the binary when it is copied, never
 * held by the page beforehand. Browsers only allow a clipboard write while the click that asked for
 * it is still fresh (Safari, strictly within the click), so a value that is still on its way is
 * handed over as a `ClipboardItem` holding the promise, which the browser accepts during the click
 * and fills when the value arrives.
 *
 * `onCleared` runs when the value is off the clipboard — because the deadline passed, or because
 * the person replaced it themselves.
 */
export async function copyForSeconds(
  value: string | Promise<string>,
  seconds: number,
  onCleared: () => void,
): Promise<void> {
  settle(current)

  const copied = Promise.resolve(value)
    .then(fingerprint)
    .catch(() => null)

  if (typeof value === 'string') {
    await navigator.clipboard.writeText(value)
  } else if (typeof ClipboardItem !== 'undefined' && navigator.clipboard.write) {
    const blob = value.then((text) => new Blob([text], { type: 'text/plain' }))
    await navigator.clipboard.write([new ClipboardItem({ 'text/plain': blob })])
  } else {
    await navigator.clipboard.writeText(await value)
  }

  const onCopyElsewhere = () => settle(handoff)

  const handoff: Handoff = {
    timer: window.setTimeout(() => {
      void copied.then(clearIfStill).finally(() => settle(handoff))
    }, seconds * 1000),
    copied,
    onCleared,
    release: () => {
      window.clearTimeout(handoff.timer)
      document.removeEventListener('copy', onCopyElsewhere)
    },
  }

  // A copy made anywhere on this page means the clipboard is no longer ours to clear.
  document.addEventListener('copy', onCopyElsewhere)

  current = handoff
}

/** Take the copy back now, if it is still there — used when the vault locks. */
export function clearNow(): void {
  const handoff = current

  if (handoff) {
    void handoff.copied.then(clearIfStill).finally(() => settle(handoff))
  }
}
