-- {TITLE}
-- Players play the sequence "{NAME}" as a gesture, over what they do. It
-- covers every bone, legs too, unless the spec gives "weights".
-- Put this file in an addon as lua/autorun/{CLASS}.lua, with the compiled
-- model beside it. Only players who use {MODEL} have the sequence:
-- this is for a player model of your own. Do not replace m_anm.mdl or other
-- files that every player model shares.
-- In the game type {CLASS} in the console.
-- Written by prybar as an example: not run in the game.

local function play(ply)
    local id = ply:LookupSequence("{SEQUENCE}")
    if id < 0 then return end
    ply:AddVCDSequenceToGestureSlot(GESTURE_SLOT_CUSTOM, id, 0, true)
end

if SERVER then
    util.AddNetworkString("{CLASS}")

    concommand.Add("{CLASS}", function(ply)
        if not IsValid(ply) then return end
        -- A gesture is not networked: every client has to play it itself.
        net.Start("{CLASS}")
        net.WriteEntity(ply)
        net.Broadcast()
    end)
else
    net.Receive("{CLASS}", function()
        local ply = net.ReadEntity()
        if IsValid(ply) then play(ply) end
    end)
end
