import { X } from "lucide-react";
import { useCallback, useEffect, useMemo, useRef } from "react";

interface VideoPreviewProps {
  src: string;
  title: string;
  startTime: number;
  endTime: number;
  onClose: () => void;
}

export default function VideoPreview({ src, title, startTime, endTime, onClose }: VideoPreviewProps) {
  const videoRef = useRef<HTMLVideoElement>(null);

  const srcWithFragment = useMemo(() => {
    return `${src}#t=${startTime},${endTime}`;
  }, [src, startTime, endTime]);

  const handleTimeUpdate = useCallback(() => {
    const video = videoRef.current;
    if (video && video.currentTime >= endTime - 0.05) {
      video.pause();
    }
  }, [endTime]);

  useEffect(() => {
    const handleEsc = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", handleEsc);
    return () => window.removeEventListener("keydown", handleEsc);
  }, [onClose]);

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/80 backdrop-blur-sm"
      onClick={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div className="bg-zinc-900 rounded-xl border border-zinc-700 shadow-2xl w-full max-w-2xl mx-4 overflow-hidden">
        <div className="flex items-center justify-between px-4 py-3 border-b border-zinc-800">
          <h3 className="text-sm font-medium text-zinc-200 truncate">{title}</h3>
          <button
            onClick={onClose}
            className="text-zinc-500 hover:text-zinc-200 transition-colors"
          >
            <X className="w-5 h-5" />
          </button>
        </div>
        <div className="bg-black">
          <video
            ref={videoRef}
            key={srcWithFragment}
            src={srcWithFragment}
            controls
            autoPlay
            onTimeUpdate={handleTimeUpdate}
            className="w-full max-h-[70vh]"
          >
            Your browser does not support video playback.
          </video>
        </div>
      </div>
    </div>
  );
}
