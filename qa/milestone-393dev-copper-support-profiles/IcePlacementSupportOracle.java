import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.LevelStorageSource;import net.minecraft.world.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.BlockState;import net.minecraft.core.*;import net.minecraft.core.registries.BuiltInRegistries;import net.minecraft.resources.Identifier;import java.util.*;import java.io.*;import java.nio.file.*;
public class IcePlacementSupportOracle{
 public static void main(String[]a)throws Exception{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("ice-placement-support");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);
 var names=new TreeSet<>(Arrays.asList(RuntimeLightProfilesOracle.NAMES));
 Direction[] faces={Direction.NORTH,Direction.EAST,Direction.SOUTH,Direction.WEST,Direction.UP,Direction.DOWN};
 try(PrintWriter out=new PrintWriter(a[0])){
 for(String name:names)for(var state:BuiltInRegistries.BLOCK.getValue(Identifier.withDefaultNamespace(name)).getStateDefinition().getPossibleStates()){
 out.printf("%s\t%b",RuntimeLightProfilesOracle.name(state),state.canBeReplaced());
 for(var f:faces)out.printf("\t%b",state.isFaceSturdy(EmptyBlockGetter.INSTANCE,BlockPos.ZERO,f));
 out.println();
 }}
 System.exit(0);
 }
}











