export function virtualWindow({
  total,
  itemHeight,
  viewportHeight,
  scrollTop,
  overscan = 0,
  fallbackHeight = 0
}) {
  const count = Math.max(0, Number(total) || 0)
  const height = Math.max(1, Number(itemHeight) || 1)
  const viewport = Math.max(1, Number(viewportHeight || fallbackHeight) || 1)
  const scroll = Math.max(0, Number(scrollTop) || 0)
  const extra = Math.max(0, Number(overscan) || 0)
  const start = Math.max(0, Math.floor(scroll / height) - extra)
  const capacity = Math.ceil(viewport / height) + extra * 2
  const end = Math.min(count, start + capacity)
  return {
    start,
    capacity,
    end,
    offset: start * height,
    totalHeight: count * height
  }
}
