// Cell colours offered in the colour pickers. These are cell data (written into the
// xlsx), not UI theme colours, so they live here rather than in tokens.css.
export const CELL_COLORS = [
  ["#FFFFFF", "#000000", "#E7E6E6", "#44546A", "#4472C4", "#ED7D31", "#A5A5A5", "#FFC000", "#5B9BD5", "#70AD47"],
  ["#F2F2F2", "#7F7F7F", "#D0CECE", "#D6DCE4", "#D9E1F2", "#FCE4D6", "#EDEDED", "#FFF2CC", "#DDEBF7", "#E2EFDA"],
  ["#D9D9D9", "#595959", "#AEAAAA", "#ACB9CA", "#B4C6E7", "#F8CBAD", "#DBDBDB", "#FFE699", "#BDD7EE", "#C6E0B4"],
  ["#C00000", "#FF0000", "#FFC000", "#FFFF00", "#92D050", "#00B050", "#00B0F0", "#0070C0", "#002060", "#7030A0"],
];

export const FONT_NAMES = ["Calibri", "Arial", "Times New Roman", "Tahoma", "Verdana", "Cambria", "Segoe UI", "Inter"];
export const FONT_SIZES = [8, 9, 10, 11, 12, 13, 14, 16, 18, 20, 24, 28, 36];

/** Highlight presets of conditional formatting (Excel's own), written into the file. */
export const COND_STYLES = {
  red: { fill: "#FFC7CE", fontColor: "#9C0006", bold: false },
  yellow: { fill: "#FFEB9C", fontColor: "#9C5700", bold: false },
  green: { fill: "#C6EFCE", fontColor: "#006100", bold: false },
  fill: { fill: "#FFC7CE", fontColor: null, bold: false },
} as const;

/** Data bar colours offered (Excel's solid and gradient fills). */
export const BAR_COLORS = ["#638EC6", "#63C384", "#FF555A", "#FFB628", "#008AEF", "#D6007B"];
