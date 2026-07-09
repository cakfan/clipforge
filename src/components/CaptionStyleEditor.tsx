import { useState } from "react";
import { ChevronDown, ChevronUp } from "lucide-react";
import type { CaptionStyle } from "../types";

const FONT_FAMILIES = ["Arial", "Inter", "Roboto", "Open Sans", "sans-serif"];
const ANIMATIONS = [
  { value: "none", label: "None" },
  { value: "fade", label: "Fade" },
  { value: "slide", label: "Slide Up" },
];

interface Props {
  style: CaptionStyle;
  onChange: (style: CaptionStyle) => void;
}

export default function CaptionStyleEditor({ style, onChange }: Props) {
  const [open, setOpen] = useState(false);

  const update = (partial: Partial<CaptionStyle>) => {
    onChange({ ...style, ...partial });
  };

  return (
    <div className="border border-zinc-800 rounded-xl overflow-hidden">
      <button
        onClick={() => setOpen(!open)}
        className="w-full flex items-center justify-between px-4 py-3 text-sm text-zinc-300 hover:text-zinc-100 transition-colors"
      >
        <span className="font-medium">Caption Style</span>
        {open ? <ChevronUp className="w-4 h-4" /> : <ChevronDown className="w-4 h-4" />}
      </button>

      {open && (
        <div className="px-4 pb-4 space-y-4">
          <div>
            <label className="block text-xs text-zinc-500 mb-1.5">Font Family</label>
            <select
              value={style.font_family}
              onChange={(e) => update({ font_family: e.target.value })}
              className="w-full bg-zinc-800 border border-zinc-700 rounded-lg px-3 py-1.5 text-sm text-zinc-200 focus:outline-none focus:border-blue-500"
            >
              {FONT_FAMILIES.map((f) => (
                <option key={f} value={f}>{f}</option>
              ))}
            </select>
          </div>

          <div>
            <label className="block text-xs text-zinc-500 mb-1.5">Font Size: {style.font_size}</label>
            <input
              type="range"
              min={24}
              max={96}
              step={2}
              value={style.font_size}
              onChange={(e) => update({ font_size: Number(e.target.value) })}
              className="w-full accent-cyan-500"
            />
            <div className="flex justify-between text-[10px] text-zinc-600 mt-0.5">
              <span>24</span>
              <span>96</span>
            </div>
          </div>

          <div className="flex gap-4">
            <div className="flex-1">
              <label className="block text-xs text-zinc-500 mb-1.5">Primary Color</label>
              <div className="flex items-center gap-2">
                <input
                  type="color"
                  value={style.font_color}
                  onChange={(e) => update({ font_color: e.target.value })}
                  className="w-8 h-8 rounded cursor-pointer border border-zinc-700 bg-transparent"
                />
                <span className="text-xs text-zinc-400 font-mono">{style.font_color}</span>
              </div>
            </div>

            <div className="flex-1">
              <label className="block text-xs text-zinc-500 mb-1.5">Secondary Color</label>
              <div className="flex items-center gap-2">
                <input
                  type="color"
                  value={style.highlight_color}
                  onChange={(e) => update({ highlight_color: e.target.value })}
                  className="w-8 h-8 rounded cursor-pointer border border-zinc-700 bg-transparent"
                />
                <span className="text-xs text-zinc-400 font-mono">{style.highlight_color}</span>
              </div>
            </div>
          </div>

          <div className="flex gap-4">
            <div className="flex-1">
              <label className="block text-xs text-zinc-500 mb-1.5">Outline Color</label>
              <div className="flex items-center gap-2">
                <input
                  type="color"
                  value={style.outline_color}
                  onChange={(e) => update({ outline_color: e.target.value })}
                  className="w-8 h-8 rounded cursor-pointer border border-zinc-700 bg-transparent"
                />
                <span className="text-xs text-zinc-400 font-mono">{style.outline_color}</span>
              </div>
            </div>

            <div className="flex-1">
              <label className="block text-xs text-zinc-500 mb-1.5">Outline Width: {style.outline_width}</label>
              <input
                type="range"
                min={1}
                max={6}
                step={1}
                value={style.outline_width}
                onChange={(e) => update({ outline_width: Number(e.target.value) })}
                className="w-full accent-cyan-500"
              />
              <div className="flex justify-between text-[10px] text-zinc-600 mt-0.5">
                <span>1</span>
                <span>6</span>
              </div>
            </div>
          </div>

          <div className="flex gap-4">
            <div className="flex-1">
              <label className="block text-xs text-zinc-500 mb-1.5">Position</label>
              <div className="flex gap-1">
                <button
                  onClick={() => update({ position: "bottom" })}
                  className={`flex-1 text-xs px-2 py-1.5 rounded transition-colors ${
                    style.position === "bottom"
                      ? "bg-cyan-600/20 text-cyan-400 border border-cyan-500/30"
                      : "text-zinc-500 hover:text-zinc-300 border border-zinc-700"
                  }`}
                >
                  Bottom
                </button>
                <button
                  onClick={() => update({ position: "top" })}
                  className={`flex-1 text-xs px-2 py-1.5 rounded transition-colors ${
                    style.position === "top"
                      ? "bg-cyan-600/20 text-cyan-400 border border-cyan-500/30"
                      : "text-zinc-500 hover:text-zinc-300 border border-zinc-700"
                  }`}
                >
                  Top
                </button>
              </div>
            </div>

            <div className="flex-1">
              <label className="block text-xs text-zinc-500 mb-1.5">Animation</label>
              <select
                value={style.animation}
                onChange={(e) => update({ animation: e.target.value })}
                className="w-full bg-zinc-800 border border-zinc-700 rounded-lg px-3 py-1.5 text-sm text-zinc-200 focus:outline-none focus:border-blue-500"
              >
                {ANIMATIONS.map((a) => (
                  <option key={a.value} value={a.value}>{a.label}</option>
                ))}
              </select>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
