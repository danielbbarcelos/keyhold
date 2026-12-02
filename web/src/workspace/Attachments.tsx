import { useEffect, useRef, useState } from 'react'
import { Download, File, FileArchive, FileImage, FileKey, FileText, Loader2, Paperclip, Trash2 } from 'lucide-react'

import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@/components/ui/alert-dialog'
import { Button } from '@/components/ui/button'
import { Tip } from '@/components/ui/tip'
import { locale, t } from '@/i18n'
import { cn } from '@/lib/utils'

import { api, ApiError, type AttachmentInfo } from '../api'
import { fromBase64url, toBase64url } from '../base64'

/**
 * The files kept inside a record.
 *
 * Saving one hands it to the browser, which asks where it goes — keyhold does not choose a place on
 * disk for a decrypted copy of anything. The bytes travel as base64 in the response rather than as
 * a download link, because a link cannot carry the session token and a route authenticated by query
 * string would put a credential into browser history.
 */
export function Attachments({ recordId }: { recordId: string }) {
  const [files, setFiles] = useState<AttachmentInfo[] | null>(null)
  const [maxBytes, setMaxBytes] = useState(0)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const [over, setOver] = useState(false)
  // A deleted file is gone for good (there is no trash for attachments), so deleting asks first.
  const [deleting, setDeleting] = useState<AttachmentInfo | null>(null)
  const picker = useRef<HTMLInputElement>(null)

  function upload(file: File) {
    void attempt(async () => {
      const bytes = new Uint8Array(await file.arrayBuffer())

      await api.addAttachment(
        recordId,
        file.name,
        file.type || 'application/octet-stream',
        toBase64url(bytes),
      )
    })
  }

  const refresh = () =>
    api
      .attachments(recordId)
      .then((answer) => {
        setFiles(answer.attachments)
        setMaxBytes(answer.max_bytes)
      })
      .catch(() => setFiles([]))

  useEffect(() => {
    void refresh()
  }, [recordId])

  async function attempt(action: () => Promise<void>) {
    setBusy(true)

    try {
      await action()
      await refresh()
      setError('')
    } catch (cause) {
      setError(cause instanceof ApiError ? cause.message : t('O Keyhold não respondeu. Tente novamente.'))
    } finally {
      setBusy(false)
    }
  }

  return (
    <div className="space-y-2">
      <h3 className="pt-2 text-sm font-bold">
        {t('Arquivos')}
      </h3>

      {files && files.length > 0 && (
        <ul className="divide-y rounded-xl border">
          {files.map((file) => {
            const Icon = iconOf(file)

            return (
              <li key={file.id} className="flex items-center gap-3 px-4 py-3.5 transition-colors hover:bg-hover">
                <span className="flex size-9 shrink-0 items-center justify-center rounded-lg bg-muted text-muted-foreground">
                  <Icon className="size-4" />
                </span>

                <span className="min-w-0 flex-1">
                  <span className="block truncate text-sm font-semibold">{file.name}</span>
                  <span className="block text-xs text-muted-foreground">
                    {size(file.size)}
                    {added(file.created_at) && ` · ${t('adicionado em {date}', { date: added(file.created_at) })}`}
                  </span>
                </span>

                <Button
                  variant="outline"
                  size="sm"
                  disabled={busy}
                  aria-label={t('Baixar {name}', { name: file.name })}
                  onClick={() =>
                    void attempt(async () => {
                      const opened = await api.openAttachment(file.id)
                      const bytes = fromBase64url(opened.data)
                      const blob = new Blob([bytes], { type: opened.mime })
                      const href = URL.createObjectURL(blob)
                      const link = document.createElement('a')

                      link.href = href
                      link.download = opened.name
                      link.click()

                      URL.revokeObjectURL(href)
                    })
                  }
                >
                  <Download />
                  {t('Baixar')}
                </Button>

                <Tip label={t('Excluir')}>
                  <Button
                    variant="ghost"
                    size="icon"
                    disabled={busy}
                    className="text-muted-foreground hover:bg-destructive/10 hover:text-destructive"
                    aria-label={t('Excluir {name}', { name: file.name })}
                    onClick={() => setDeleting(file)}
                  >
                    <Trash2 />
                  </Button>
                </Tip>
              </li>
            )
          })}
        </ul>
      )}

      <AlertDialog open={deleting !== null} onOpenChange={(open) => !open && setDeleting(null)}>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>{t('Excluir arquivo')}</AlertDialogTitle>
            <AlertDialogDescription>
              <strong>{deleting?.name}</strong>{' '}
              {t('será excluído deste registro permanentemente. Arquivos não vão para a lixeira, e esta ação não pode ser desfeita.')}
            </AlertDialogDescription>
          </AlertDialogHeader>

          <AlertDialogFooter>
            <AlertDialogCancel>{t('Cancelar')}</AlertDialogCancel>
            <AlertDialogAction
              variant="destructive"
              onClick={() => {
                const file = deleting

                setDeleting(null)

                if (file) void attempt(() => api.deleteAttachment(file.id).then(() => {}))
              }}
            >
              {t('Excluir arquivo')}
            </AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>

      <input
        ref={picker}
        type="file"
        className="hidden"
        onChange={(event) => {
          const file = event.target.files?.[0]
          event.target.value = ''

          if (file) {
            upload(file)
          }
        }}
      />

      {/* A place to drop a file as well as a button to pick one: dragging from the file manager is
          how most people already hold the file they mean to keep. */}
      <button
        type="button"
        disabled={busy}
        onClick={() => picker.current?.click()}
        onDragOver={(event) => {
          event.preventDefault()
          setOver(true)
        }}
        onDragLeave={() => setOver(false)}
        onDrop={(event) => {
          event.preventDefault()
          setOver(false)

          const file = event.dataTransfer.files?.[0]

          if (file) {
            upload(file)
          }
        }}
        className={cn(
          'flex w-full flex-col items-center gap-1.5 rounded-xl border border-dashed border-input px-3 py-5 text-center text-xs text-muted-foreground transition-colors hover:bg-hover',
          over && 'border-ring bg-hover',
        )}
      >
        {busy ? <Loader2 className="size-5 animate-spin" /> : <Paperclip className="size-5" />}
        <span className="text-sm font-semibold text-foreground">{t('Anexar arquivo')}</span>
        {maxBytes > 0 && (
          <span>
            {t('Até {mb} MB. O nome e o tipo são cifrados junto com o conteúdo.', { mb: Math.round(maxBytes / (1024 * 1024)) })}
          </span>
        )}
      </button>

      {error && <p className="text-sm text-destructive">{error}</p>}
    </div>
  )
}

/** A face for the file: keys and certificates, images, archives, text, anything else. */
function iconOf(file: AttachmentInfo) {
  const name = file.name.toLowerCase()

  if (/\.(p8|p12|pfx|pem|key|cer|crt|der|csr|jks|keystore|mobileprovision|ppk|pub|asc|gpg|kdbx)$/.test(name)) return FileKey
  if (file.mime.startsWith('image/')) return FileImage
  if (/\.(zip|tar|gz|tgz|7z|rar|bz2|xz)$/.test(name)) return FileArchive
  if (file.mime.startsWith('text/') || /\.(txt|md|json|ya?ml|env|csv|conf|ini|xml)$/.test(name)) return FileText

  return File
}

/** The day the file was added, in the interface's language. */
function added(at: string): string {
  const date = new Date(at)

  return Number.isNaN(date.getTime())
    ? ''
    : date.toLocaleDateString(locale(), { day: '2-digit', month: '2-digit', year: 'numeric' })
}

function size(bytes: number): string {
  if (bytes < 1024) {
    return `${bytes} B`
  }

  if (bytes < 1024 * 1024) {
    return `${(bytes / 1024).toFixed(1)} kB`
  }

  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`
}
