import { useEffect, useMemo, useState } from 'react'
import {
  CartesianGrid,
  Line,
  LineChart,
  ResponsiveContainer,
  Tooltip,
  XAxis,
  YAxis,
} from 'recharts'

type ApiNumber = number | string | null | undefined
type ConnectionState = 'connecting' | 'live' | 'reconnecting' | 'disconnected'

interface Fill {
  symbol: string
  side: string
  quantity: ApiNumber
  fill_price: ApiNumber
  gross_notional: ApiNumber
  fee_paid: ApiNumber
  slippage_bps: ApiNumber
  ts_ms: number
}

interface DashboardState {
  symbol: string
  last_price: ApiNumber
  cash: ApiNumber
  equity: ApiNumber
  position_qty: ApiNumber
  average_entry: ApiNumber
  unrealized_pnl: ApiNumber
  realized_pnl: ApiNumber
  trade_count: number
  latest_signal: string
  latest_fill: Fill | null
  updated_at_ms: number
}

interface ChartPoint {
  t: string
  price: number
  equity: number
}

const MAX_SERIES_POINTS = 180

function toNumber(value: ApiNumber): number {
  if (typeof value === 'number') {
    return Number.isFinite(value) ? value : 0
  }
  if (typeof value === 'string') {
    const parsed = Number(value)
    return Number.isFinite(parsed) ? parsed : 0
  }
  return 0
}

function formatMoney(value: ApiNumber): string {
  return toNumber(value).toFixed(4)
}

function formatQty(value: ApiNumber): string {
  return toNumber(value).toFixed(6)
}

function timeLabel(tsMs: number): string {
  if (!tsMs) {
    return '--:--:--'
  }
  return new Date(tsMs).toLocaleTimeString()
}

function statusPillClassName(connection: ConnectionState): string {
  switch (connection) {
    case 'live':
      return 'bg-emerald-500/10 text-emerald-300 border-emerald-500/30'
    case 'reconnecting':
      return 'bg-amber-500/10 text-amber-200 border-amber-500/30'
    case 'disconnected':
      return 'bg-rose-500/10 text-rose-200 border-rose-500/30'
    default:
      return 'bg-slate-500/10 text-slate-300 border-slate-500/30'
  }
}

function appendPoint(series: ChartPoint[], next: ChartPoint): ChartPoint[] {
  const withNext = [...series, next]
  if (withNext.length <= MAX_SERIES_POINTS) {
    return withNext
  }
  return withNext.slice(withNext.length - MAX_SERIES_POINTS)
}

function MetricCard(props: { label: string; value: string; valueClassName?: string }) {
  const { label, value, valueClassName } = props
  return (
    <div className="rounded-xl border border-slate-800 bg-slate-900/70 p-4 shadow-lg shadow-black/20">
      <p className="text-xs uppercase tracking-wide text-slate-400">{label}</p>
      <p className={`mt-2 text-2xl font-semibold text-slate-100 ${valueClassName ?? ''}`}>{value}</p>
    </div>
  )
}

function App() {
  const [dashboardState, setDashboardState] = useState<DashboardState | null>(null)
  const [series, setSeries] = useState<ChartPoint[]>([])
  const [connection, setConnection] = useState<ConnectionState>('connecting')

  useEffect(() => {
    let isMounted = true
    let eventSource: EventSource | null = null

    const handleUpdate = (nextState: DashboardState) => {
      if (!isMounted) {
        return
      }
      setDashboardState(nextState)
      setSeries((prev) =>
        appendPoint(prev, {
          t: timeLabel(nextState.updated_at_ms),
          price: toNumber(nextState.last_price),
          equity: toNumber(nextState.equity),
        }),
      )
      setConnection('live')
    }

    const connect = () => {
      eventSource = new EventSource('/api/stream')
      eventSource.addEventListener('update', (event) => {
        try {
          const nextState = JSON.parse(event.data) as DashboardState
          handleUpdate(nextState)
        } catch {
          // Ignore malformed payloads and continue streaming.
        }
      })

      eventSource.onerror = () => {
        if (isMounted) {
          setConnection('reconnecting')
        }
      }
    }

    fetch('/api/state')
      .then((response) => response.json() as Promise<DashboardState>)
      .then(handleUpdate)
      .catch(() => {
        if (isMounted) {
          setConnection('disconnected')
        }
      })
      .finally(connect)

    return () => {
      isMounted = false
      if (eventSource) {
        eventSource.close()
      }
    }
  }, [])

  const totalPnl = useMemo(() => {
    if (!dashboardState) {
      return 0
    }
    return toNumber(dashboardState.realized_pnl) + toNumber(dashboardState.unrealized_pnl)
  }, [dashboardState])

  const totalPnlClass = totalPnl >= 0 ? 'text-emerald-300' : 'text-rose-300'
  const realizedClass =
    dashboardState && toNumber(dashboardState.realized_pnl) >= 0 ? 'text-emerald-300' : 'text-rose-300'
  const unrealizedClass =
    dashboardState && toNumber(dashboardState.unrealized_pnl) >= 0 ? 'text-emerald-300' : 'text-rose-300'

  return (
    <main className="min-h-screen bg-gradient-to-b from-slate-950 via-slate-950 to-slate-900 p-4 md:p-8">
      <div className="mx-auto flex w-full max-w-7xl flex-col gap-6">
        <header className="flex flex-col gap-4 rounded-2xl border border-slate-800 bg-slate-900/80 p-6 shadow-2xl shadow-black/30 md:flex-row md:items-end md:justify-between">
          <div>
            <p className="text-sm text-slate-400">Rust Paper Trading Engine</p>
            <h1 className="mt-1 text-2xl font-bold tracking-tight text-white md:text-3xl">
              Live Trading Dashboard
            </h1>
          </div>
          <div
            className={`inline-flex w-fit items-center gap-2 rounded-full border px-3 py-1 text-xs font-semibold uppercase tracking-wide ${statusPillClassName(connection)}`}
          >
            <span className="h-2 w-2 rounded-full bg-current" />
            {connection}
          </div>
        </header>

        <section className="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-4">
          <MetricCard label="Symbol" value={dashboardState?.symbol ?? '-'} />
          <MetricCard label="Last Price" value={formatMoney(dashboardState?.last_price)} />
          <MetricCard label="Latest Signal" value={dashboardState?.latest_signal?.toUpperCase() ?? 'HOLD'} />
          <MetricCard label="Trade Count" value={String(dashboardState?.trade_count ?? 0)} />
          <MetricCard label="Cash" value={formatMoney(dashboardState?.cash)} />
          <MetricCard label="Equity" value={formatMoney(dashboardState?.equity)} valueClassName={totalPnlClass} />
          <MetricCard
            label="Realized PnL"
            value={formatMoney(dashboardState?.realized_pnl)}
            valueClassName={realizedClass}
          />
          <MetricCard
            label="Unrealized PnL"
            value={formatMoney(dashboardState?.unrealized_pnl)}
            valueClassName={unrealizedClass}
          />
          <MetricCard label="Position Qty" value={formatQty(dashboardState?.position_qty)} />
          <MetricCard label="Avg Entry" value={formatMoney(dashboardState?.average_entry)} />
          <MetricCard label="Total PnL" value={totalPnl.toFixed(4)} valueClassName={totalPnlClass} />
          <MetricCard label="Updated At" value={timeLabel(dashboardState?.updated_at_ms ?? 0)} />
        </section>

        <section className="grid grid-cols-1 gap-4 xl:grid-cols-2">
          <div className="rounded-2xl border border-slate-800 bg-slate-900/80 p-4 shadow-lg shadow-black/20">
            <h2 className="text-sm font-semibold uppercase tracking-wide text-slate-300">Price</h2>
            <div className="mt-3 h-72">
              <ResponsiveContainer width="100%" height="100%">
                <LineChart data={series}>
                  <CartesianGrid stroke="#1e293b" strokeDasharray="2 2" />
                  <XAxis dataKey="t" tick={{ fill: '#94a3b8', fontSize: 12 }} minTickGap={30} />
                  <YAxis tick={{ fill: '#94a3b8', fontSize: 12 }} width={90} />
                  <Tooltip />
                  <Line
                    type="monotone"
                    dataKey="price"
                    stroke="#60a5fa"
                    strokeWidth={2}
                    dot={false}
                    isAnimationActive={false}
                  />
                </LineChart>
              </ResponsiveContainer>
            </div>
          </div>

          <div className="rounded-2xl border border-slate-800 bg-slate-900/80 p-4 shadow-lg shadow-black/20">
            <h2 className="text-sm font-semibold uppercase tracking-wide text-slate-300">Equity</h2>
            <div className="mt-3 h-72">
              <ResponsiveContainer width="100%" height="100%">
                <LineChart data={series}>
                  <CartesianGrid stroke="#1e293b" strokeDasharray="2 2" />
                  <XAxis dataKey="t" tick={{ fill: '#94a3b8', fontSize: 12 }} minTickGap={30} />
                  <YAxis tick={{ fill: '#94a3b8', fontSize: 12 }} width={90} />
                  <Tooltip />
                  <Line
                    type="monotone"
                    dataKey="equity"
                    stroke="#34d399"
                    strokeWidth={2}
                    dot={false}
                    isAnimationActive={false}
                  />
                </LineChart>
              </ResponsiveContainer>
            </div>
          </div>
        </section>

        <section className="grid grid-cols-1 gap-4 xl:grid-cols-2">
          <div className="rounded-2xl border border-slate-800 bg-slate-900/80 p-4 shadow-lg shadow-black/20">
            <h2 className="text-sm font-semibold uppercase tracking-wide text-slate-300">Latest Fill</h2>
            <pre className="mt-3 overflow-x-auto rounded-lg bg-slate-950 p-3 text-xs text-slate-300">
              {dashboardState?.latest_fill ? JSON.stringify(dashboardState.latest_fill, null, 2) : 'No fills yet.'}
            </pre>
          </div>
          <div className="rounded-2xl border border-slate-800 bg-slate-900/80 p-4 shadow-lg shadow-black/20">
            <h2 className="text-sm font-semibold uppercase tracking-wide text-slate-300">Position Snapshot</h2>
            <dl className="mt-3 grid grid-cols-2 gap-3 text-sm">
              <dt className="text-slate-400">Position Qty</dt>
              <dd className="text-right text-slate-200">{formatQty(dashboardState?.position_qty)}</dd>
              <dt className="text-slate-400">Average Entry</dt>
              <dd className="text-right text-slate-200">{formatMoney(dashboardState?.average_entry)}</dd>
              <dt className="text-slate-400">Realized PnL</dt>
              <dd className={`text-right ${realizedClass}`}>{formatMoney(dashboardState?.realized_pnl)}</dd>
              <dt className="text-slate-400">Unrealized PnL</dt>
              <dd className={`text-right ${unrealizedClass}`}>{formatMoney(dashboardState?.unrealized_pnl)}</dd>
              <dt className="text-slate-400">Latest Signal</dt>
              <dd className="text-right text-slate-200">{dashboardState?.latest_signal?.toUpperCase() ?? 'HOLD'}</dd>
            </dl>
          </div>
        </section>
      </div>
    </main>
  )
}

export default App
