/**
 * Reading a photo the user picks into a small data URL for the background (TRK-13).
 * Big phone photos are scaled down first, so a background fits in the device's save space.
 *
 * @module ui/image-file
 */

/** Longest side kept, pixels. Enough to trace a kart track; small enough to save on a phone. */
export const MAX_IMAGE_PX = 2048

/** JPEG quality for the stored image, 0 to 1. */
const JPEG_QUALITY = 0.85

/** A picked image, ready to store. */
export interface PickedImage {
  /** The image, scaled down and re-encoded, as a data URL. */
  readonly dataUrl: string
  /** Height over width. */
  readonly aspect: number
}

/**
 * The size to draw an image at so its longest side is at most {@link MAX_IMAGE_PX}.
 *
 * @param width - Natural width, pixels.
 * @param height - Natural height, pixels.
 * @returns The scaled width and height, whole pixels, at least 1.
 */
export function fittedSize(width: number, height: number): { width: number; height: number } {
  // Never scale up; scale down so the longer side fits.
  const k = Math.min(1, MAX_IMAGE_PX / Math.max(width, height, 1))
  return { width: Math.max(1, Math.round(width * k)), height: Math.max(1, Math.round(height * k)) }
}

/**
 * Loads an image file into an element the canvas can draw.
 *
 * @param file - The picked file.
 * @returns The loaded image.
 */
function loadImage(file: Blob): Promise<HTMLImageElement> {
  // An object URL avoids reading the whole file into a string first; it is released once loaded.
  return new Promise((resolve, reject) => {
    const url = URL.createObjectURL(file)
    const img = new Image()
    img.onload = () => {
      URL.revokeObjectURL(url)
      resolve(img)
    }
    img.onerror = () => {
      URL.revokeObjectURL(url)
      reject(new Error('That file could not be read as an image.'))
    }
    img.src = url
  })
}

/**
 * Reads a picked image file, scaled down and re-encoded as JPEG.
 *
 * @param file - The file from the picker.
 * @returns The data URL and the image's shape.
 */
export async function readImageFile(file: Blob): Promise<PickedImage> {
  // Step 1: decode it and work out the stored size.
  const img = await loadImage(file)
  const { width, height } = fittedSize(img.naturalWidth, img.naturalHeight)
  // Step 2: draw it onto a canvas of that size, on white so transparent areas stay light.
  const canvas = document.createElement('canvas')
  canvas.width = width
  canvas.height = height
  const ctx = canvas.getContext('2d')
  if (!ctx) throw new Error('This browser cannot prepare images.')
  ctx.fillStyle = '#ffffff'
  ctx.fillRect(0, 0, width, height)
  ctx.drawImage(img, 0, 0, width, height)
  // Step 3: JPEG keeps photos small.
  return { dataUrl: canvas.toDataURL('image/jpeg', JPEG_QUALITY), aspect: height / width }
}
