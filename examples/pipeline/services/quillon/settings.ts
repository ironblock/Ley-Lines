// Keys of the billing run's config file.
export const CUTOFF_HOUR = "cutoff_hour";
export const BATCH_SIZE = "batch_size";

export function cutoffHour(config: Map<string, number>): number {
  return config.get(CUTOFF_HOUR) ?? 22;
}
