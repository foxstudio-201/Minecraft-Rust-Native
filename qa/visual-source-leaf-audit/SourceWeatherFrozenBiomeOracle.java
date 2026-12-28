import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.core.*;import net.minecraft.core.registries.*;import net.minecraft.data.registries.VanillaRegistries;import net.minecraft.world.level.biome.*;import net.minecraft.world.level.levelgen.*;import net.minecraft.world.level.levelgen.densityfunction.*;import java.io.*;
public class SourceWeatherFrozenBiomeOracle{
public static void main(String[] a)throws Exception{
SharedConstants.tryDetectVersion();Bootstrap.bootStrap();
var lookup=VanillaRegistries.createWorldLookup();var setting=lookup.lookupOrThrow(Registries.NOISE_SETTINGS).getOrThrow(NoiseGeneratorSettings.OVERWORLD);long seed=2641;
var noise=RandomState.createForTesting(lookup.lookupOrThrow(Registries.NOISE),seed,setting.value());
var list=new MultiNoiseBiomeSourceParameterList(MultiNoiseBiomeSourceParameterList.Preset.OVERWORLD,lookup.lookupOrThrow(Registries.BIOME)).parameters();
var climate=noise.createClimateSampler(SamplerContext.builder().useBufferArena(new DensityBufferPool(10)).enableCaches().build());
var zoom=new BiomeManager((x,y,z)->list.findValue(climate.sample(x,y,z)),BiomeManager.obfuscateSeed(seed));
try(var out=new PrintWriter(a[0])){for(int y:new int[]{63,64,65,126})for(int x=-2943;x<=-2941;x++)for(int z=6939;z<=6941;z++){var p=new BlockPos(x,y,z);out.printf("B\t%d\t%d\t%d\t%d\t%s%n",seed,x,y,z,zoom.getBiome(p).unwrapKey().orElseThrow().identifier());}}
}}