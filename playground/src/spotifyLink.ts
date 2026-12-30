const types = ["track", "album", "artist", "playlist", "show", "episode"];
const web = /^https:\/\/open\.spotify\.com\/(?:intl-[a-z]{2}\/)?([a-z]+)\/([a-z0-9]{22})\/?(?:[?#][\w.%&=+:#-]*)?$/i;
const uri = /^spotify:([a-z]+):([a-z0-9]{22})$/i;

// Match the original spelling before any URL parser can resolve dot segments or backslashes.
export function spotifyLink(input: string): string {
  const value = input.trim();
  const match = web.exec(value) ?? uri.exec(value);
  if (!match || !types.includes(match[1])) return "";
  return `https://open.spotify.com/${match[1]}/${match[2]}`;
}
