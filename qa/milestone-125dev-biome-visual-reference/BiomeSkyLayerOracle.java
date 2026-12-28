import java.io.*;
import java.util.*;
import java.util.zip.ZipFile;
import com.google.gson.*;
import com.mojang.serialization.JsonOps;
import org.joml.Vector3fc;
import net.minecraft.SharedConstants;
import net.minecraft.server.Bootstrap;
import net.minecraft.core.*;
import net.minecraft.core.registries.*;
import net.minecraft.data.registries.VanillaRegistries;
import net.minecraft.world.attribute.*;
import net.minecraft.world.level.biome.*;
import net.minecraft.world.level.levelgen.*;
import net.minecraft.world.level.levelgen.densityfunction.*;
import net.minecraft.world.phys.Vec3;
import net.minecraft.world.clock.*;
import net.minecraft.world.timeline.AttributeTrack;
public class BiomeSkyLayerOracle{
 static class Clock implements ClockInstance{long tick;public long totalTicks(){return tick;}public float partialTick(){return 0f;}public float rate(){return 1f;}public boolean isPaused(){return false;}}
 static class Weather implements WeatherAttributes.WeatherAccess{float rain,thunder;public float rainLevel(){return rain;}public float thunderLevel(){return thunder;}}
 static JsonObject read(ZipFile jar,String p)throws Exception{try(Reader r=new InputStreamReader(jar.getInputStream(jar.getEntry(p)))){return JsonParser.parseReader(r).getAsJsonObject();}}
 @SuppressWarnings({"unchecked","rawtypes"}) static void addTrack(EnvironmentAttributeSystem.Builder b,EnvironmentAttribute attr,JsonElement source,Holder<WorldClock> clock,ClockManager manager,int period){var track=(AttributeTrack)AttributeTrack.createCodec(attr).parse(JsonOps.INSTANCE,source).getOrThrow();b.addTimeBasedLayer(attr,track.bakeSampler(attr,clock,Optional.of(period),manager));}
 public static void main(String[] args)throws Exception{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var lookup=VanillaRegistries.createWorldLookup();var setting=lookup.lookupOrThrow(Registries.NOISE_SETTINGS).getOrThrow(NoiseGeneratorSettings.OVERWORLD);long seed=2641;
  var noise=RandomState.createForTesting(lookup.lookupOrThrow(Registries.NOISE),seed,setting.value());var bl=lookup.lookupOrThrow(Registries.BIOME);var list=new MultiNoiseBiomeSourceParameterList(MultiNoiseBiomeSourceParameterList.Preset.OVERWORLD,bl).parameters();var climate=noise.createClimateSampler(SamplerContext.builder().useBufferArena(new DensityBufferPool(10)).enableCaches().build());var zoom=new BiomeManager((x,y,z)->list.findValue(climate.sample(x,y,z)),BiomeManager.obfuscateSeed(seed));BiomeResolver resolver=(x,y,z)->zoom.getBiome(new BlockPos(x,y,z));
  var cams=new ArrayList<Vec3>();cams.add(new Vec3(.5,69.62,.5));cams.add(new Vec3(1417.5,105.62,2350.5));cams.add(new Vec3(-2941.5,126.62,6940.5));cams.add(new Vec3(126.5,-19.38,-174.5));for(int i=0;i<96;i++)cams.add(new Vec3((i*98761)%20001-10000+.37,(i*23)%380-64+.62,(i*37919)%13001-6500+.81));
  try(ZipFile jar=new ZipFile(args[1]);PrintWriter out=new PrintWriter(args[0])){
   var b=EnvironmentAttributeSystem.builder();var dim=read(jar,"data/minecraft/dimension_type/overworld.json").getAsJsonObject("attributes");var filtered=new JsonObject();String sk="minecraft:visual/sky_color",fo="minecraft:visual/fog_color";for(String n:new String[]{sk,fo})if(dim.has(n))filtered.add(n,dim.get(n));b.addConstantLayer(EnvironmentAttributeMap.CODEC.parse(JsonOps.INSTANCE,filtered).getOrThrow());
   // Exactly original static layer order then dynamic layers, without invoking or altering a user world.
   var m=EnvironmentAttributeSystem.class.getDeclaredMethod("addBiomeLayer",EnvironmentAttributeSystem.Builder.class,HolderLookup.class,BiomeResolver.class);m.setAccessible(true);m.invoke(null,b,bl,resolver);
   var day=read(jar,"data/minecraft/timeline/day.json");var tracks=day.getAsJsonObject("tracks");int period=day.get("period_ticks").getAsInt();Clock c=new Clock();Holder<WorldClock> clock=Holder.direct(new WorldClock());ClockManager manager=h->c;addTrack(b,EnvironmentAttributes.SKY_COLOR,tracks.get(sk),clock,manager,period);addTrack(b,EnvironmentAttributes.FOG_COLOR,tracks.get(fo),clock,manager,period);Weather weather=new Weather();WeatherAttributes.addBuiltinLayers(b,weather);var system=b.build();
   int row=0;for(Vec3 cam:cams){var interp=new SpatialAttributeInterpolator().sampleBiomes(resolver,cam);for(long tick:new long[]{0,4000,12000,13400,18000,23999})for(int w=0;w<5;w++){c.tick=tick;weather.rain=new float[]{0f,.25f,1f,1f,.8f}[w];weather.thunder=new float[]{0f,0f,0f,1f,.5f}[w];system.invalidateTickCache();Vector3fc sky=system.getValue(EnvironmentAttributes.SKY_COLOR,cam,interp),fog=system.getValue(EnvironmentAttributes.FOG_COLOR,cam,interp);out.printf(Locale.ROOT,"%d\t%s\t%s\t%s\t%d\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s%n",row,cam.x,cam.y,cam.z,tick,weather.rain,weather.thunder,sky.x(),sky.y(),sky.z(),fog.x(),fog.y(),fog.z());}row++;}
  }
 }
}
