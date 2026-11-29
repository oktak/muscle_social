export function countWords(text: string): number {
  return text
    .split(/\s+/u)
    .filter(Boolean)
    .map((token) => {
      let cjk = 0
      for (const char of token) {
        const code = char.codePointAt(0) ?? 0
        if ((code >= 0x3400 && code <= 0x9fff) || (code >= 0xf900 && code <= 0xfaff)) {
          cjk += 1
        }
      }
      return cjk > 0 ? cjk : 1
    })
    .reduce((sum, n) => sum + n, 0)
}
