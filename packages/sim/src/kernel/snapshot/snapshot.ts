import { Hasher } from '../hash';
import { BinaryReader, BinaryWriter, SnapshotError } from './binary';

export const SNAPSHOT_MAGIC = 0x54525453; // bytes 'S','T','R','T' (little-endian u32)
export const SNAPSHOT_VERSION = 1;
const TRAILER_BYTES = 8;

export interface SnapshotParts {
  readonly schemaSignature: string;
  readonly pipelineSignature: string;
  readonly body: Uint8Array;
}

const checksum = (bytes: Uint8Array): readonly [number, number] =>
  new Hasher().bytes(bytes).digestParts();

/** file = magic, version, schema sig, pipeline sig, body, trailer(hash of everything before it). */
export function encodeSnapshot(p: SnapshotParts): Uint8Array {
  const w = new BinaryWriter(p.body.length + 128);
  w.u32(SNAPSHOT_MAGIC)
    .u16(SNAPSHOT_VERSION)
    .u16(0)
    .str(p.schemaSignature)
    .str(p.pipelineSignature)
    .u32(p.body.length)
    .bytes(p.body);
  const [a, b] = checksum(w.finish());
  w.u32(a).u32(b);
  return w.finish();
}

export function decodeSnapshot(bytes: Uint8Array): SnapshotParts {
  if (bytes.length < 8 + TRAILER_BYTES) throw new SnapshotError('snapshot too short');
  const head = new BinaryReader(bytes);
  if (head.u32() !== SNAPSHOT_MAGIC) throw new SnapshotError('bad magic: not a STRATA snapshot');
  const version = head.u16();
  if (version !== SNAPSHOT_VERSION)
    throw new SnapshotError(`unsupported snapshot version ${version}`);
  const bodyEnd = bytes.length - TRAILER_BYTES;
  const [a, b] = checksum(bytes.subarray(0, bodyEnd));
  const tail = new BinaryReader(bytes.subarray(bodyEnd));
  if (tail.u32() !== a || tail.u32() !== b)
    throw new SnapshotError('snapshot checksum mismatch (corrupt or truncated)');
  head.u16();
  const schemaSignature = head.str();
  const pipelineSignature = head.str();
  const len = head.u32();
  if (head.remaining !== len + TRAILER_BYTES) throw new SnapshotError('snapshot length mismatch');
  const body = head.bytes(len);
  return { schemaSignature, pipelineSignature, body };
}
