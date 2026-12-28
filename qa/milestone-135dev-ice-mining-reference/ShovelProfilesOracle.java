import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.LevelStorageSource;import net.minecraft.server.level.*;import net.minecraft.world.item.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.BlockState;import net.minecraft.core.*;import net.minecraft.core.registries.BuiltInRegistries;import net.minecraft.resources.Identifier;import java.nio.file.*;import java.util.*;import java.io.*;
public class ShovelProfilesOracle{
 public static void main(String[]a)throws Exception{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("shovel-fixture");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);
 var names=new TreeSet<>(Arrays.asList(RuntimeLightProfilesOracle.NAMES));
 Item[] tools={Items.WOODEN_SHOVEL,Items.STONE_SHOVEL,Items.IRON_SHOVEL,Items.GOLDEN_SHOVEL,Items.DIAMOND_SHOVEL,Items.NETHERITE_SHOVEL};
 try(PrintWriter o=new PrintWriter(a[0])){
 for(var n:names){var block=BuiltInRegistries.BLOCK.getValue(Identifier.withDefaultNamespace(n));for(var state:block.getStateDefinition().getPossibleStates()){
  o.printf("%s",RuntimeLightProfilesOracle.name(state));
  for(Item it:tools){var stack=new ItemStack(it);o.printf("\t%.9g\t%b",stack.getDestroySpeed(state),stack.isCorrectToolForDrops(state));}
  o.println();
 }}
 }
 System.exit(0);
 }
}

