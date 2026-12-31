-- {TITLE}
-- An entity with this model that plays the sequence "{NAME}": {WHEN}.
-- Put this file in an addon as lua/entities/{CLASS}.lua, with the compiled
-- model beside it, then spawn it from the spawn menu.
-- Written by prybar as an example: not run in the game.

ENT.Type = "anim"
ENT.Base = "base_anim"
ENT.PrintName = "{TITLE}"
ENT.Category = "prybar examples"
ENT.Spawnable = true
ENT.AutomaticFrameAdvance = true

local function play(entity)
    local id = entity:LookupSequence("{SEQUENCE}")
    if id < 0 then return end
    entity:ResetSequence(id)
    entity:SetCycle(0)
    entity:SetPlaybackRate(1)
end

if SERVER then
    -- The spawn menu needs this.
    function ENT:SpawnFunction(ply, tr, class)
        if not tr.Hit then return end
        local entity = ents.Create(class)
        entity:SetPos(tr.HitPos + tr.HitNormal * 16)
        entity:Spawn()
        entity:Activate()
        return entity
    end

    function ENT:Initialize()
        self:SetModel("{MODEL}")
        -- A model without a collision model gets its box instead.
        if not self:PhysicsInit(SOLID_VPHYSICS) then
            self:SetSolid(SOLID_BBOX)
        end
{START}
    end
{USE}end

-- Without a think on every tick the animation stutters.
function ENT:Think()
    self:NextThink(CurTime())
    return true
end
