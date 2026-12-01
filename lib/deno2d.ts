export function read2DGridString(input_data: string): string[][] {
	return read2DGrid(input_data, (value) => value);
}

export function read2DGrid<T>(input_data: string, mapper: (value: string) => T): T[][] {
	return input_data.split("\n").map((line) => line.split("").map(mapper));
}

export type Position = [number, number];

export function posEq([ax, ay]: Position, [bx, by]: Position): boolean {
	return ax === bx && ay === by;
}

export function pos2str([x, y]: Position): string {
	return `${x},${y}`;
}
