MEMORY
{
  /* The last 2 KB page (0x0801F800) keeps the settings: see storage.rs. */
  FLASH : ORIGIN = 0x08000000, LENGTH = 126K
  RAM   : ORIGIN = 0x20000000, LENGTH = 32K
}
