import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.core.*;import net.minecraft.core.registries.BuiltInRegistries;import net.minecraft.resources.Identifier;import net.minecraft.world.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.BlockState;import net.minecraft.tags.BlockTags;import java.nio.file.*;import java.util.*;import java.io.*;
class IceBlockProfileOracle {
 static String key(BlockState s){String n=BuiltInRegistries.BLOCK.getKey(s.getBlock()).toString();TreeMap<String,String> p=new TreeMap<>();s.getValues().forEach(v->p.put(v.property().getName(),v.valueName()));return p.isEmpty()?n:n+"["+String.join(",",p.entrySet().stream().map(v->v.getKey()+"="+v.getValue()).toList())+"]";}
 public static void main(String[]a)throws Exception{SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=net.minecraft.world.level.storage.LevelStorageSource.createDefault(Path.of(a[1])).createAccess("ice-profile-fixture");var srv=net.minecraft.gametest.framework.GameTestServer.create(Thread.currentThread(),acc,net.minecraft.server.packs.repository.ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=net.minecraft.gametest.framework.GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var ice=Blocks.ICE.defaultBlockState();var level=srv.overworld();try(var out=new PrintWriter(a[0])){out.printf(Locale.ROOT,"I\t%.9f\t%.9f\t%d\t%s\n",ice.getBlock().getFriction(),ice.getDestroySpeed(level,BlockPos.ZERO),ice.getLightDampening(),key(((IceBlock)ice.getBlock()).meltsInto()));for(var n:new TreeSet<String>(Arrays.asList(RuntimeLightProfilesOracle.NAMES))){for(var s:BuiltInRegistries.BLOCK.getValue(Identifier.withDefaultNamespace(n)).getStateDefinition().getPossibleStates()){out.printf("S\t%s\t%b\t%b",key(s),s.is(BlockTags.ICE_MELTS_WHEN_DESTROYED_ABOVE),s.liquid());for(var d:Direction.values())out.printf("\t%b",ice.skipRendering(s,d));out.println();}}for(var n:List.of("brittle_ice","frosted_ice")){for(var s:BuiltInRegistries.BLOCK.getValue(Identifier.withDefaultNamespace(n)).getStateDefinition().getPossibleStates()){out.printf("S\t%s\t%b\t%b",key(s),s.is(BlockTags.ICE_MELTS_WHEN_DESTROYED_ABOVE),s.liquid());for(var d:Direction.values())out.printf("\t%b",ice.skipRendering(s,d));out.println();}}}System.exit(0);}
}








