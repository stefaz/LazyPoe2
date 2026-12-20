<script setup lang="ts">
import { computed, ref, watch } from "vue";
import type { ParsedItem } from "../item/parser";
import { utilityData, utilityPreview, thaumaturgicFluxes } from "../item/utility-crafting";
import { priceLabel, prices, valueLabel } from "../prices";
import { materialsValue } from "../item/crafting-cost";
import { SPECIALISED_CURRENCIES } from "../item/specialised-crafting";
const props=defineProps<{item:ParsedItem;itemClass?:string;units?:string[];baseName?:string}>();
const chosen=ref("Artificer's Orb");
const socketLimit=ref<number | "">("");
const emptySockets=ref<number | "">("");
const restrictionsChecked=ref(false);
const benchUnlocked=ref(false);
watch(()=>props.item,()=>{socketLimit.value="";emptySockets.value="";restrictionsChecked.value=false;benchUnlocked.value=false;});
const preview=computed(()=>utilityPreview(props.item,props.itemClass,chosen.value, {
  socketLimit:socketLimit.value === "" ? undefined : Number(socketLimit.value),
  emptySockets:emptySockets.value === "" ? undefined : Number(emptySockets.value),
  augmentRestrictionsChecked:restrictionsChecked.value,
  benchUnlocked:benchUnlocked.value,
},props.baseName));
const cost=computed(()=>{
  const materials=preview.value.materials;
  if(materials?.length){
    const total=materialsValue(materials,prices.snapshot?.values);
    return total===undefined ? "" : valueLabel(total,props.units??[]);
  }
  return priceLabel(chosen.value,props.units??[]);
});
</script>
<template>
  <details class="utility-crafts">
    <summary>Quality, sockets and augments — simulated effects and limits</summary>
    <p>Definitions include legacy items; availability depends on your league. A missing price does not establish removal.</p>
    <select v-model="chosen" aria-label="Crafting material">
      <optgroup label="Item skill levels and bases"><option>Perfect Flux</option><option>Verisium Runeforging</option></optgroup>
      <optgroup label="Kalguuran gem levels"><option v-for="name in thaumaturgicFluxes" :key="name">{{ name }}</option></optgroup>
      <optgroup label="Specialised and destructive previews"><option v-for="name in SPECIALISED_CURRENCIES" :key="name">{{ name }}</option></optgroup>
      <optgroup label="Gem sockets and quality"><option>Lesser Jeweller's Orb</option><option>Greater Jeweller's Orb</option><option>Perfect Jeweller's Orb</option><option>Gemcutter's Prism</option></optgroup>
      <optgroup label="Vaal quality infusers"><option>Vaal Armourer's Infuser</option><option>Vaal Blacksmith's Infuser</option><option>Vaal Arcanist's Infuser</option><option>Vaal Catalysing Infuser</option></optgroup>
      <optgroup label="Sockets and tablets"><option>Artificer's Orb</option><option>Ancient Infuser</option></optgroup>
      <optgroup label="Catalysts"><option v-for="c in utilityData.catalysts" :key="c.name">{{ c.name }}</option></optgroup>
      <optgroup label="Augments"><option v-for="a in utilityData.augments" :key="a.name">{{ a.name }}</option></optgroup>
    </select>
    <details>
      <summary>Simulation assumptions — never read from the game</summary>
      <label>Socket limit <input v-model.number="socketLimit" type="number" min="0" step="1" /></label>
      <label>Empty sockets <input v-model.number="emptySockets" type="number" min="0" step="1" /></label>
      <label><input v-model="restrictionsChecked" type="checkbox" /> Assume item restrictions and character-wide augment limits allow this insertion</label>
      <label><input v-model="benchUnlocked" type="checkbox" /> Assume the required Anvil recipe is unlocked</label>
      <p>These inputs only change the preview. They do not change your item or send an action to the game.</p>
    </details>
    <p>{{ preview.eligible === true ? 'Eligible' : preview.eligible === false ? 'Not eligible' : 'Conditional: required state is not in this copy' }}</p>
    <p style="white-space: pre-line">{{ preview.effect }}</p>
    <p>{{ preview.limit }}</p>
    <p v-if="preview.materials">Recipe: {{ preview.materials.map(m=>`${m.count} ${m.name}`).join(' + ') }}</p>
    <p v-if="units?.length">Total per use: {{ cost || 'unavailable — price missing' }}</p>
    <p v-if="preview.replacesQuality">The previous catalyst quality type is replaced; it is not stacked.</p>
  </details>
</template>
