// Shared components, hooks and formatting.
import { ask, open, revealItemInDir } from './platform'
import { createContext, useCallback, useContext, useEffect, useState, type ButtonHTMLAttributes, type ReactNode } from 'react'
import { api, type Game, type Spec } from './api'

export type Page =
  | 'dashboard' | 'library' | 'game' | 'backport' | 'modifications' | 'backups' | 'restore'
  | 'builder' | 'queue' | 'packages' | 'exploit-host' | 'logs' | 'settings' | 'about'

export interface Shell {
  /** Increments whenever the queue changes, so views reload. */
  tick: number
  refresh: () => void
  games: Game[]
  selected: number | null
  select: (id: number | null) => void
  go: (page: Page, gameId?: number) => void
  notify: (message: string, tone?: 'good' | 'bad') => void
  addFolders: () => Promise<void>
  progress: Record<number, { done: number; total: number; current: string }>
}

export const ShellContext = createContext<Shell>(null as unknown as Shell)
export const useShell = () => useContext(ShellContext)

/** Loads data and reloads it when the dependencies or the queue change. */
export function useLoad<T>(load: () => Promise<T>, deps: unknown[]) {
  const { tick } = useShell()
  const [data, setData] = useState<T>()
  const [error, setError] = useState('')
  const [loading, setLoading] = useState(true)
  const key = JSON.stringify(deps)
  useEffect(() => setData(undefined), [key])
  useEffect(() => {
    let current = true
    setLoading(true)
    load()
      .then((value) => current && (setData(value), setError('')))
      .catch((reason) => current && setError(String(reason)))
      .finally(() => current && setLoading(false))
    return () => {
      current = false
    }
  }, [key, tick])
  return { data, error, loading }
}

/** Runs an action and shows any error. */
export function useAction() {
  const { notify, refresh } = useShell()
  return useCallback(
    async (action: () => Promise<unknown>, done?: string) => {
      try {
        await action()
        if (done) notify(done, 'good')
      } catch (reason) {
        notify(String(reason), 'bad')
      }
      refresh()
    },
    [notify, refresh],
  )
}

export function useQueue() {
  const act = useAction()
  return (gameIds: number[], spec: Spec) => act(() => api.enqueue(gameIds, spec), 'Added to the queue')
}

/** One click: back up, backport to SDK 4 and build the package for one game. */
export function OneClickButton({ gameId, go }: { gameId: number; go?: () => void }) {
  const queue = useQueue()
  return (
    <Button
      tone="primary"
      title="Backs up the game, backports it to SDK 4 and builds a verified FPKG. The game files are not changed."
      onClick={async () => {
        await queue([gameId], { kind: 'backport_and_build', target_sdk: 4 })
        go?.()
      }}
    >
      Backup + Backport + Build
    </Button>
  )
}

/** Builds a package from the dump as it is, for consoles that need no backport. */
export function ConvertButton({ gameIds, go }: { gameIds: number[]; go?: () => void }) {
  const queue = useQueue()
  return (
    <Button
      title="Builds a verified FPKG straight from the game folder. No backup, no backport; the game files are only read."
      onClick={async () => {
        await queue(gameIds, { kind: 'build', options: { source: 'dump', output_dir: null, file_name: null, passcode: '', overwrite: false } })
        go?.()
      }}
    >
      Convert to PKG
    </Button>
  )
}

/** Irreversible, one game at a time: deletes the game dump and work files after showing exactly what goes. */
export function CleanupButton({ gameId, ready }: { gameId: number; ready: boolean }) {
  const { notify } = useShell()
  const queue = useQueue()
  const [busy, setBusy] = useState(false)
  const start = async () => {
    setBusy(true)
    try {
      const plan = await api.cleanupPreview(gameId)
      if (plan.problems.length) return notify(plan.problems.join(' · '), 'bad')
      const message = [
        `Permanently delete ${plan.files} files (${bytes(plan.bytes)}), including the original game dump and all backups?`,
        `Game folder:\n${plan.game_folder}`,
        ...(plan.work_folder.startsWith(plan.game_folder) ? [] : [`Work folder:\n${plan.work_folder}`]),
        `Kept:\n${plan.keep.join('\n')}`,
        'Only continue if you have already installed and tested the package. Its checksum is checked first. If it does not work, you will have to dump the game again. This cannot be undone.',
      ].join('\n\n')
      const agreed = await ask(message, { title: 'Delete everything but the package', kind: 'warning', okLabel: 'Delete permanently', cancelLabel: 'Cancel' })
      if (agreed) await queue([gameId], { kind: 'cleanup' })
    } catch (reason) {
      notify(String(reason), 'bad')
    } finally {
      setBusy(false)
    }
  }
  return (
    <Button tone="danger" disabled={busy || !ready} title={ready ? undefined : 'Available once a verified package has been built'} onClick={start}>
      {busy ? 'Checking…' : 'Delete all but PKG…'}
    </Button>
  )
}

export const confirmAction = (message: string, title: string) => ask(message, { title, kind: 'warning' })
export const pickFolder = async (title: string) => (await open({ directory: true, title })) as string | null
export const reveal = (path: string) => revealItemInDir(path)

export function bytes(n: number | null | undefined) {
  if (n == null) return '–'
  const units = ['B', 'KB', 'MB', 'GB', 'TB']
  let i = 0
  while (n >= 1024 && i < units.length - 1) {
    n /= 1024
    i++
  }
  return `${i ? n.toFixed(1) : n} ${units[i]}`
}

export const when = (iso: string | null | undefined) => (iso ? new Date(iso).toLocaleString() : '–')
export const words = (value: string) => value.replace(/_/g, ' ')

export function Button({ tone = 'plain', className = '', ...props }: ButtonHTMLAttributes<HTMLButtonElement> & { tone?: 'plain' | 'primary' | 'danger' }) {
  const tones = {
    plain: 'border-line bg-raised hover:border-accent-soft',
    primary: 'border-accent bg-accent text-white hover:brightness-110',
    danger: 'border-bad/50 bg-raised text-bad hover:border-bad',
  }
  return (
    <button
      type="button"
      className={`rounded-md border px-3 py-1.5 font-medium transition disabled:cursor-not-allowed disabled:opacity-45 ${tones[tone]} ${className}`}
      {...props}
    />
  )
}

export function Panel({ title, actions, children }: { title?: string; actions?: ReactNode; children: ReactNode }) {
  return (
    <section className="rounded-lg border border-line bg-panel p-4">
      {(title || actions) && (
        <header className="mb-3 flex flex-wrap items-center justify-between gap-2">
          {title && <h2 className="text-base font-semibold">{title}</h2>}
          <div className="flex flex-wrap gap-2">{actions}</div>
        </header>
      )}
      {children}
    </section>
  )
}

const toneOf: Record<string, string> = {
  verified: 'text-good', completed: 'text-good', backported: 'text-good', works: 'text-good', pass: 'text-good',
  partial: 'text-warn', interrupted: 'text-warn', unverified: 'text-warn', running: 'text-accent-soft', warning: 'text-warn',
  pending: 'text-warn', blocked: 'text-bad', failed: 'text-bad', fails: 'text-bad', fail: 'text-bad',
}

export function Badge({ value, label }: { value: string; label?: string }) {
  return (
    <span className={`inline-block rounded border border-current/30 px-1.5 py-0.5 text-xs whitespace-nowrap ${toneOf[value] ?? 'text-muted'}`}>
      {label ?? words(value)}
    </span>
  )
}

export function Notice({ tone = 'warn', children }: { tone?: 'warn' | 'bad' | 'info'; children: ReactNode }) {
  const tones = { warn: 'border-warn/40 text-warn', bad: 'border-bad/50 text-bad', info: 'border-line text-muted' }
  return <div className={`rounded-md border bg-raised/60 px-3 py-2 ${tones[tone]}`}>{children}</div>
}

export function Empty({ children }: { children: ReactNode }) {
  return <p className="py-6 text-center text-muted">{children}</p>
}

export function Loading({ error, loading }: { error: string; loading: boolean }) {
  if (error) return <Notice tone="bad">{error}</Notice>
  return loading ? <Empty>Loading…</Empty> : null
}

export function Bar({ done, total }: { done: number; total: number }) {
  const percent = total > 0 ? Math.min(100, Math.round((done / total) * 100)) : 0
  return (
    <div className="h-1.5 w-full overflow-hidden rounded bg-canvas" role="progressbar" aria-valuenow={percent} aria-valuemin={0} aria-valuemax={100}>
      <div className="h-full bg-accent-soft transition-[width]" style={{ width: `${percent}%` }} />
    </div>
  )
}

export function Facts({ items }: { items: [string, ReactNode][] }) {
  return (
    <dl className="grid grid-cols-[max-content_1fr] gap-x-6 gap-y-1.5">
      {items.map(([name, value]) => (
        <div key={name} className="contents">
          <dt className="text-muted">{name}</dt>
          <dd className="min-w-0 break-all select-text">{value ?? '–'}</dd>
        </div>
      ))}
    </dl>
  )
}

export function GameIcon({ game, size = 56 }: { game: { id: number; info: { has_icon: boolean } }; size?: number }) {
  const [src, setSrc] = useState<string | null>(null)
  useEffect(() => {
    setSrc(null)
    if (game.info.has_icon) api.gameIcon(game.id).then(setSrc, () => setSrc(null))
  }, [game.id, game.info.has_icon])
  const style = { width: size, height: size }
  return src ? (
    <img src={src} alt="" style={style} className="shrink-0 rounded-md object-cover" />
  ) : (
    <div style={style} className="grid shrink-0 place-items-center rounded-md bg-raised text-xs text-muted" aria-hidden>
      PS5
    </div>
  )
}

export function GamePicker() {
  const { games, selected, select } = useShell()
  return (
    <label className="flex items-center gap-2">
      <span className="text-muted">Game</span>
      <select className="min-w-72" value={selected ?? ''} onChange={(e) => select(e.target.value ? Number(e.target.value) : null)}>
        <option value="">Choose a game…</option>
        {games.map((game) => (
          <option key={game.id} value={game.id}>
            {game.info.title} · {game.key} {game.info.version ?? ''}
          </option>
        ))}
      </select>
    </label>
  )
}

/** Wraps pages that work on the selected game. */
export function ForGame({ children }: { children: (game: Game) => ReactNode }) {
  const { games, selected, go } = useShell()
  const game = games.find((g) => g.id === selected)
  return (
    <div className="space-y-4">
      <GamePicker />
      {game ? (
        <div key={game.id} className="space-y-4">{children(game)}</div>
      ) : games.length ? (
        <Empty>Choose a game to continue.</Empty>
      ) : (
        <Empty>
          Your library is empty. <button className="text-accent-soft underline" onClick={() => go('library')}>Add a game folder</button>.
        </Empty>
      )}
    </div>
  )
}
