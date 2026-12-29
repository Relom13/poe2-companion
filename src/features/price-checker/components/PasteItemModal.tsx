import { useState } from "react";
import { SAMPLE_ITEMS } from "../../../data/sampleItems";

interface Props {
  open: boolean;
  onClose: () => void;
  onParse: (rawText: string) => void;
}

export function PasteItemModal({ open, onClose, onParse }: Props) {
  const [pasteText, setPasteText] = useState("");

  if (!open) return null;

  const handleParse = (raw: string) => {
    setPasteText("");
    onParse(raw);
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4">
      <div className="exile-brackets w-full max-w-xl rounded-none border border-outline-variant bg-surface-container p-5">
        <h3 className="text-sm font-bold text-stone-100">Paste or Load a Test PoE 2 Item</h3>
        <div className="mt-2.5 flex flex-wrap gap-1.5">
          {SAMPLE_ITEMS.map((s) => (
            <button
              key={s.label}
              onClick={() => handleParse(s.rawText)}
              className="rounded border border-stone-700 bg-stone-800 px-2.5 py-1 text-[11px] text-stone-200 hover:border-amber-500/50 cursor-pointer"
            >
              {s.label}
            </button>
          ))}
        </div>
        <textarea
          value={pasteText}
          onChange={(e) => setPasteText(e.target.value)}
          placeholder="Paste raw English PoE 2 item text (Ctrl+C / Ctrl+Alt+C)..."
          rows={9}
          className="mt-3 w-full rounded-lg border border-stone-700 bg-stone-950 p-3 font-mono text-xs text-stone-200 focus:border-amber-500 focus:outline-none"
        />
        <div className="mt-3 flex justify-end gap-2">
          <button
            onClick={onClose}
            className="rounded-lg border border-stone-700 px-3 py-1.5 text-xs text-stone-300 hover:bg-stone-800 cursor-pointer"
          >
            Cancel
          </button>
          <button
            onClick={() => handleParse(pasteText)}
            disabled={!pasteText.trim()}
            className="rounded-lg bg-amber-500 px-4 py-1.5 text-xs font-bold text-stone-950 hover:bg-amber-400 disabled:opacity-40 cursor-pointer"
          >
            Parse Item Offline
          </button>
        </div>
      </div>
    </div>
  );
}
