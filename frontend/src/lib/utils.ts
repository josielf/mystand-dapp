/**
 * Lightweight class-name merger — substituto local de clsx.
 * Filtra valores falsy e une os restantes com espaço.
 *
 * @example
 *   cn('px-4', isActive && 'bg-stellar-blue', undefined)
 *   // → 'px-4 bg-stellar-blue'
 */
export function cn(
  ...classes: (string | false | null | undefined)[]
): string {
  return classes.filter(Boolean).join(' ');
}
