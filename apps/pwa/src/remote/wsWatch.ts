export const WS_WAIT_MS: readonly number[] = [2500, 3000, 6000, 12_000]

export class WorkspaceWatch {
  private timer: ReturnType<typeof setTimeout> | null = null
  private generation = 0
  private got = false
  private readonly ask: () => Promise<unknown>
  private readonly delays: readonly number[]

  constructor(ask: () => Promise<unknown>, delays: readonly number[] = WS_WAIT_MS) {
    this.ask = ask
    this.delays = delays
  }

  start(): void {
    this.generation++
    this.clear()
    if (!this.got) this.schedule(this.generation, 0)
  }

  received(): void {
    this.got = true
    this.clear()
  }

  stop(): void {
    this.generation++
    this.got = false
    this.clear()
  }

  private clear(): void {
    if (this.timer) clearTimeout(this.timer)
    this.timer = null
  }

  private schedule(generation: number, step: number): void {
    const ms = this.delays[step]
    if (ms === undefined) return
    this.timer = setTimeout(() => {
      this.timer = null
      if (generation !== this.generation || this.got) return
      const next = () => {
        if (generation === this.generation && !this.got) this.schedule(generation, step + 1)
      }
      this.ask().then(next, next)
    }, ms)
  }
}
