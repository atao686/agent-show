import { useMemo, useRef, useState } from "react";
import type { ReactNode } from "react";

interface VirtualListProps<T> {
  items: T[];
  selectedKey?: string;
  getKey: (item: T) => string;
  label: string;
  rowHeight?: number;
  height?: number;
  onSelect: (item: T) => void;
  onHorizontalMove?: (delta: -1 | 1) => void;
  renderItem: (item: T, selected: boolean) => ReactNode;
}

export function VirtualList<T>({
  items,
  selectedKey,
  getKey,
  label,
  rowHeight = 76,
  height = 456,
  onSelect,
  onHorizontalMove,
  renderItem,
}: VirtualListProps<T>) {
  const [scrollTop, setScrollTop] = useState(0);
  const viewport = useRef<HTMLDivElement>(null);
  const overscan = 4;
  const start = Math.max(0, Math.floor(scrollTop / rowHeight) - overscan);
  const count = Math.ceil(height / rowHeight) + overscan * 2;
  const end = Math.min(items.length, start + count);
  const visible = useMemo(() => items.slice(start, end), [end, items, start]);

  function selectIndex(index: number) {
    if (items.length === 0) return;
    const bounded = Math.max(0, Math.min(items.length - 1, index));
    const top = bounded * rowHeight;
    const bottom = top + rowHeight;
    const currentBottom = scrollTop + height;
    let nextScroll = scrollTop;
    if (top < scrollTop) nextScroll = top;
    if (bottom > currentBottom) nextScroll = bottom - height;
    if (viewport.current) viewport.current.scrollTop = nextScroll;
    setScrollTop(nextScroll);
    onSelect(items[bounded]);
  }

  const selectedIndex = Math.max(
    0,
    items.findIndex((item) => getKey(item) === selectedKey),
  );

  return (
    <div
      ref={viewport}
      className="virtual-list"
      style={{ height }}
      role="listbox"
      aria-label={label}
      aria-activedescendant={selectedKey ? `asset-${safeId(selectedKey)}` : undefined}
      tabIndex={0}
      onScroll={(event) => setScrollTop(event.currentTarget.scrollTop)}
      onKeyDown={(event) => {
        if (event.key === "ArrowLeft" && onHorizontalMove) {
          event.preventDefault();
          onHorizontalMove(-1);
          return;
        }
        if (event.key === "ArrowRight" && onHorizontalMove) {
          event.preventDefault();
          onHorizontalMove(1);
          return;
        }
        let next: number | undefined;
        if (event.key === "ArrowDown") next = selectedIndex + 1;
        if (event.key === "ArrowUp") next = selectedIndex - 1;
        if (event.key === "Home") next = 0;
        if (event.key === "End") next = items.length - 1;
        if (event.key === "Enter") next = selectedIndex;
        if (next !== undefined) {
          event.preventDefault();
          selectIndex(next);
        }
      }}
    >
      <div
        className="virtual-list__canvas"
        style={{ height: items.length * rowHeight }}
      >
        {visible.map((item, offset) => {
          const key = getKey(item);
          const selected = key === selectedKey;
          return (
            <button
              id={`asset-${safeId(key)}`}
              type="button"
              role="option"
              aria-selected={selected}
              className={`virtual-row ${selected ? "virtual-row--selected" : ""}`}
              style={{
                height: rowHeight - 8,
                transform: `translateY(${(start + offset) * rowHeight + 4}px)`,
              }}
              key={key}
              onClick={() => onSelect(item)}
            >
              {renderItem(item, selected)}
            </button>
          );
        })}
      </div>
    </div>
  );
}

function safeId(value: string) {
  return value.replace(/[^a-zA-Z0-9_-]/g, "-");
}
