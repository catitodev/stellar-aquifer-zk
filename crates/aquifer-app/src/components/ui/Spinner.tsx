interface SpinnerProps {
  size?: 'sm' | 'md' | 'lg';
  className?: string;
}

const sizeClasses = {
  sm: 'h-4 w-4',
  md: 'h-6 w-6',
  lg: 'h-10 w-10',
};

export function Spinner({ size = 'md', className = '' }: SpinnerProps) {
  return (
    <div className={`flex items-center justify-center ${className}`} role="status">
      <div
        className={`${sizeClasses[size]} animate-spin rounded-full 
          border-2 border-gray-300 dark:border-gray-600 
          border-t-primary-500`}
      />
      <span className="sr-only">Loading...</span>
    </div>
  );
}
