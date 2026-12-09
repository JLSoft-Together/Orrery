import Foundation

enum SampleCode {
    static func generate(lines target: Int) -> String {
        var out: [String] = []
        out.reserveCapacity(target + 40)
        var n = 0
        while out.count < target {
            let id = n
            out.append("import { ref, computed, type Ref } from 'vue'")
            out.append("")
            out.append("/* block comment for module \(id)")
            out.append("   spanning several lines */")
            out.append("export interface Item\(id) {")
            out.append("  readonly id: number")
            out.append("  name: string")
            out.append("  tags?: Array<string>")
            out.append("}")
            out.append("")
            out.append("export class Store\(id)<T extends Item\(id)> {")
            out.append("  private items: Map<number, T> = new Map()")
            out.append("  private readonly label = `store-\(id)-${Date.now()}`")
            out.append("")
            out.append("  async load(url: string, retries = 3): Promise<T[]> {")
            out.append("    // fetch with retry, 0x\(String(id, radix: 16)) and 42.5e3")
            out.append("    for (let i = 0; i < retries; i++) {")
            out.append("      const res = await fetch(url + '?page=' + i + \"&n=\(id)\")")
            out.append("      if (!res.ok) { continue }")
            out.append("      const data = (await res.json()) as T[]")
            out.append("      data.forEach((it) => this.items.set(it.id, it))")
            out.append("      return data")
            out.append("    }")
            out.append("    throw new Error(`failed after ${retries} retries`)")
            out.append("  }")
            out.append("")
            out.append("  get size(): number {")
            out.append("    return this.items.size")
            out.append("  }")
            out.append("}")
            out.append("")
            out.append("export function useStore\(id)(source: Ref<string>) {")
            out.append("  const store = new Store\(id)<Item\(id)>()")
            out.append("  const count = computed(() => store.size * \(id % 7 + 1))")
            out.append("  return { store, count }")
            out.append("}")
            out.append("")
            n += 1
        }
        return out.prefix(target).joined(separator: "\n") + "\n"
    }
}
