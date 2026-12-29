use super::{EventKind, Input, World, MAX_INPUTS, TOWN_NAMES};
use crate::{calendar::DAYS_PER_WEEK, demo_world::Decree};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Relocation {
    pub origin: usize,
    pub destination: usize,
    pub members: u32,
}

impl World {
    pub fn relocation_plan(
        &self,
        resident: usize,
        destination: usize,
    ) -> Result<Relocation, &'static str> {
        let campaign = self
            .campaign()
            .ok_or("El traslado requiere una campaña diaria.")?;
        let person = self
            .try_person(resident)
            .filter(|person| person.died.is_none())
            .ok_or("Selecciona a un habitante vivo.")?;
        let target = self.towns().get(destination).ok_or("Destino inválido.")?;
        let origin = person.town;
        if self.finished() {
            return Err("La partida terminó.");
        }
        if origin == destination {
            return Err("Selecciona otro pueblo.");
        }
        if campaign.island(origin) != campaign.island(destination) {
            return Err("Un hogar solo puede trasladarse por tierra a un pueblo de su isla.");
        }
        if !self.towns[origin].drought() {
            return Err("El traslado asistido se habilita durante una sequía.");
        }
        if campaign.last_relocation[origin].is_some_and(|day| campaign.day() - day < DAYS_PER_WEEK)
        {
            return Err("El pueblo ya atendió un traslado esta semana.");
        }
        if target.drought()
            || campaign
                .well(destination)
                .is_some_and(|well| well.water < 20)
        {
            return Err("El destino tiene problemas de agua.");
        }
        if campaign
            .food_report(destination)
            .is_some_and(|report| report.shortage_percent() >= 15)
        {
            return Err("El destino tiene escasez de alimento.");
        }
        let life = campaign.life(resident).expect("living resident");
        let members = campaign.homes[life.household].members.len() as u32;
        if members > target.available_capacity() {
            return Err("El destino no tiene espacio para todo el hogar.");
        }
        if campaign.inputs.len() >= MAX_INPUTS {
            return Err("Se alcanzó el límite de órdenes.");
        }
        Ok(Relocation {
            origin,
            destination,
            members,
        })
    }

    pub fn relocate_household(
        &mut self,
        resident: usize,
        destination: usize,
    ) -> Result<Relocation, &'static str> {
        let plan = self.relocation_plan(resident, destination)?;
        let origin = plan.origin;
        let tick = self.tick();
        let mut campaign = self.campaign.take().expect("validated relocation");
        let home = campaign.lives[resident].household;
        let members = campaign.homes[home].members.clone();
        campaign.homes[home].town = destination;
        campaign.moments.left_town(home);
        campaign.home_moved(home, origin);
        campaign.young_left(&members, origin, destination);
        self.towns[origin].population -= plan.members;
        self.towns[destination].population += plan.members;
        for &id in &members {
            self.people[id].town = destination;
            if campaign.lives[id].practitioner {
                campaign.practitioners[origin] -= 1;
                campaign.practitioners[destination] += 1;
            }
        }
        campaign.last_relocation[origin] = Some(campaign.day());
        campaign.relocations += 1;
        campaign.inputs.push(Input::Relocate {
            tick,
            resident,
            destination,
        });
        let imposed = self.towns[origin]
            .order
            .is_some_and(|(decree, _)| decree == Decree::Drought);
        let cause = if imposed {
            campaign.decree_causes[origin]
        } else {
            campaign.weather_causes[origin]
        };
        let text = format!(
            "El hogar de {} ({} personas) se trasladó de {} a {} por la sequía.",
            self.people[resident].name(resident),
            plan.members,
            TOWN_NAMES[origin],
            TOWN_NAMES[destination]
        );
        campaign.event_add(
            EventKind::Relocation,
            Some(destination),
            &members,
            cause,
            text.clone(),
        );
        campaign.end_posts(self);
        campaign.refresh_markets(self);
        self.campaign = Some(campaign);
        self.log(text);
        Ok(plan)
    }
}
