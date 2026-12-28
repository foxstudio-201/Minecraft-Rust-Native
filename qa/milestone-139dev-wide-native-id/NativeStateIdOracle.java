import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.core.registries.BuiltInRegistries;import net.minecraft.world.level.block.Block;import net.minecraft.world.level.block.state.BlockState;import net.minecraft.world.item.Item;import java.io.*;import java.util.*;
public class NativeStateIdOracle {
 public static void main(String[]a)throws Exception{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();
 TreeMap<Integer,String> states=new TreeMap<>();for(Block b:BuiltInRegistries.BLOCK){for(BlockState s:b.getStateDefinition().getPossibleStates()){var old=states.put(Block.getId(s),RuntimeLightProfilesOracle.name(s));if(old!=null)throw new IllegalStateException("Duplicate source state ID");}}
 TreeMap<Integer,String> items=new TreeMap<>();for(Item i:BuiltInRegistries.ITEM){items.put(BuiltInRegistries.ITEM.getId(i),BuiltInRegistries.ITEM.getKey(i).toString());}
 try(var out=new PrintWriter(a[0])){for(var e:states.entrySet())out.printf("B\t%d\t%s%n",e.getKey(),e.getValue());for(var e:items.entrySet())out.printf("I\t%d\t%s%n",e.getKey(),e.getValue());}
 System.out.printf("source states=%d max=%d items=%d max=%d blocks=%d%n",states.size(),states.lastKey(),items.size(),items.lastKey(),BuiltInRegistries.BLOCK.size());
 }
}
