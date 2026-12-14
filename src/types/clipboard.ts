export type ClipKind = "text" | "image";

export interface ClipItem {
  id: number;
  kind: ClipKind;
  text_preview: string;
  full_text: string;
  thumbnail_base64: string | null;
  width: number | null;
  height: number | null;
}