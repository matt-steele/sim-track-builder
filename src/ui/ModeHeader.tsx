/**
 * The header: the app's name and its menu. The app has one mode today, building the 2D layout;
 * a 3D mode will add its switch here.
 *
 * @module ui/ModeHeader
 */
import { AppMenu } from './AppMenu'

/**
 * The header's contents.
 *
 * @returns The title and the menu.
 */
export function ModeHeader() {
  // The menu sits at the end of the header, where a 3D mode switch can join it later.
  return (
    <>
      <img src="/favicon.svg" width="32" height="32" alt="" />
      <h1 className="app-title">Sim Track Builder</h1>
      <AppMenu />
    </>
  )
}
