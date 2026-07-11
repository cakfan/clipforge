interface SkeletonBoxProps {
  className?: string;
}

function SkeletonBox({ className = "" }: SkeletonBoxProps) {
  return <div className={`animate-pulse bg-zinc-800/60 rounded-lg ${className}`} />;
}

function SkeletonText({ className = "" }: SkeletonBoxProps) {
  return <div className={`animate-pulse bg-zinc-800/60 rounded h-3.5 ${className}`} />;
}

function SkeletonCard({ className = "" }: SkeletonBoxProps) {
  return (
    <div className={`bg-zinc-900/60 rounded-xl border border-zinc-800 p-5 space-y-4 ${className}`}>
      <div className="flex items-center gap-2.5">
        <SkeletonBox className="w-7 h-7 rounded-lg shrink-0" />
        <div className="space-y-2 flex-1">
          <SkeletonText className="w-1/3" />
          <SkeletonText className="w-2/3" />
        </div>
      </div>
      <SkeletonBox className="h-9 w-full" />
      <SkeletonBox className="h-9 w-full" />
      <SkeletonBox className="h-9 w-full" />
    </div>
  );
}

export default function Skeleton({ children }: { children?: React.ReactNode }) {
  return <>{children}</>;
}

Skeleton.Box = SkeletonBox;
Skeleton.Text = SkeletonText;
Skeleton.Card = SkeletonCard;
