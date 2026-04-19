export type ResultKind = 'File' | 'Folder' | 'App';

export interface SearchResult {
  id: string;
  kind: ResultKind;
  name: string;
  path: string;
  score: number;
  icon: string | null;
}
