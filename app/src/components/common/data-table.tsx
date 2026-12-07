import { useEffect, useRef, type ReactNode } from "react";
import { useVirtualizer } from "@tanstack/react-virtual";

import { cn } from "@/lib/utils";

export type Column<T> = {
  id: string;
  header: string;
  /** CSS grid track, e.g. `minmax(0,2fr)` or `5rem`. */
  width: string;
  cell: (row: T) => ReactNode;
  align?: "left" | "right";
};

type DataTableProps<T> = {
  rows: T[];
  columns: Column<T>[];
  rowKey: (row: T) => number | string;
  onRowClick?: (row: T) => void;
  rowHeight?: number;
  /** Called when the last rendered row is close to the end, to load the next page. */
  onEndReached?: () => void;
  label: string;
};

/** Virtualized table: only visible rows are in the DOM, so 1.000+ rows scroll smoothly. */
export function DataTable<T>({
  rows,
  columns,
  rowKey,
  onRowClick,
  rowHeight = 56,
  onEndReached,
  label,
}: DataTableProps<T>) {
  const scrollRef = useRef<HTMLDivElement>(null);
  const virtualizer = useVirtualizer({
    count: rows.length,
    getScrollElement: () => scrollRef.current,
    estimateSize: () => rowHeight,
    overscan: 10,
  });
  const template = columns.map((c) => c.width).join(" ");
  const virtualRows = virtualizer.getVirtualItems();
  const lastIndex = virtualRows[virtualRows.length - 1]?.index ?? -1;
  useEffect(() => {
    if (onEndReached && lastIndex >= 0 && lastIndex >= rows.length - 20) onEndReached();
  }, [lastIndex, rows.length, onEndReached]);

  return (
    <div role="table" aria-label={label} aria-rowcount={rows.length} className="flex min-h-0 flex-1 flex-col rounded-lg border">
      <div role="row" className="grid border-b bg-muted/50 px-3 text-xs font-medium text-muted-foreground" style={{ gridTemplateColumns: template }}>
        {columns.map((column) => (
          <div
            role="columnheader"
            key={column.id}
            className={cn("truncate px-2 py-2", column.align === "right" && "text-right")}
          >
            {column.header}
          </div>
        ))}
      </div>
      <div ref={scrollRef} className="min-h-0 flex-1 overflow-auto">
        <div className="relative w-full" style={{ height: virtualizer.getTotalSize() }}>
          {virtualRows.map((virtualRow) => {
            const row = rows[virtualRow.index];
            return (
              <div
                role="row"
                key={rowKey(row)}
                tabIndex={onRowClick ? 0 : undefined}
                onClick={onRowClick ? () => onRowClick(row) : undefined}
                onKeyDown={
                  onRowClick
                    ? (event) => {
                        if (event.key === "Enter") onRowClick(row);
                      }
                    : undefined
                }
                className={cn(
                  "absolute left-0 grid w-full items-center border-b px-3 text-sm",
                  onRowClick &&
                    "cursor-pointer hover:bg-muted/50 focus-visible:bg-muted focus-visible:outline-none",
                )}
                style={{
                  gridTemplateColumns: template,
                  height: virtualRow.size,
                  transform: `translateY(${virtualRow.start}px)`,
                }}
              >
                {columns.map((column) => (
                  <div
                    role="cell"
                    key={column.id}
                    className={cn("min-w-0 truncate px-2", column.align === "right" && "text-right")}
                  >
                    {column.cell(row)}
                  </div>
                ))}
              </div>
            );
          })}
        </div>
      </div>
    </div>
  );
}
