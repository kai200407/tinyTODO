export interface Todo {
  id: number;
  title: string;
  completed: boolean;
  reminder_time?: number; // Unix Timestamp
  is_notified: boolean;
  created_at: number;
}
