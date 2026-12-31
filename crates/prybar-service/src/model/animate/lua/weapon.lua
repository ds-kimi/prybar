-- {TITLE}
-- A scripted weapon that plays the sequence "{NAME}" of this view model.
-- Put this file in an addon as lua/weapons/{CLASS}.lua, with the compiled
-- model beside it, then take the weapon from the spawn menu.
-- Written by prybar as an example: not run in the game.

SWEP.PrintName = "{TITLE}"
SWEP.Category = "prybar examples"
SWEP.Base = "weapon_base"
SWEP.Spawnable = true
SWEP.ViewModel = "{MODEL}"
SWEP.WorldModel = "models/weapons/w_pistol.mdl"
SWEP.UseHands = false -- true for a c_ model, which takes the player's hands

SWEP.Primary.ClipSize = 17
SWEP.Primary.DefaultClip = 68
SWEP.Primary.Automatic = false
SWEP.Primary.Ammo = "Pistol"

SWEP.Secondary.ClipSize = -1
SWEP.Secondary.DefaultClip = -1
SWEP.Secondary.Automatic = false
SWEP.Secondary.Ammo = "none"

{HOOK}
