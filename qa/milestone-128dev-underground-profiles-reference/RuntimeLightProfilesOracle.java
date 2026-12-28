import net.minecraft.SharedConstants;
import net.minecraft.server.Bootstrap;
import net.minecraft.core.Direction;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.Identifier;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.lighting.LightEngine;
import net.minecraft.world.level.lighting.ChunkSkyLightSources;
import net.minecraft.world.phys.shapes.Shapes;
import net.minecraft.world.phys.shapes.VoxelShape;
import java.nio.file.*;
import java.util.*;
import java.io.*;
class RuntimeLightProfilesOracle {
 static final Direction[] DIR={Direction.EAST,Direction.WEST,Direction.UP,Direction.DOWN,Direction.SOUTH,Direction.NORTH};
 static final String[] NAMES=("air grass_block dirt stone oak_log oak_leaves sand oak_planks bedrock oak_slab oak_stairs oak_fence short_grass dandelion cobblestone mossy_cobblestone granite polished_granite diorite polished_diorite andesite polished_andesite sandstone red_sandstone bricks stone_bricks mossy_stone_bricks cracked_stone_bricks chiseled_stone_bricks spruce_planks birch_planks jungle_planks acacia_planks dark_oak_planks mangrove_planks cherry_planks bamboo_planks pale_oak_planks obsidian coal_block iron_block glowstone torch glass water deepslate gravel copper_ore raw_copper_block lava basalt soul_soil blue_ice crafting_table cobbled_deepslate oak_sapling farmland wheat furnace coal_ore deepslate_coal_ore iron_ore deepslate_iron_ore raw_iron_block tuff calcite cinnabar coarse_dirt mud mycelium packed_ice podzol red_sand snow_block sulfur terracotta orange_terracotta yellow_terracotta brown_terracotta red_terracotta white_terracotta light_gray_terracotta deepslate_copper_ore powder_snow gold_ore deepslate_gold_ore redstone_ore deepslate_redstone_ore diamond_ore deepslate_diamond_ore lapis_ore deepslate_lapis_ore clay magma_block emerald_ore deepslate_emerald_ore").split(" ");
 static String name(BlockState s){String n=BuiltInRegistries.BLOCK.getKey(s.getBlock()).toString();TreeMap<String,String> p=new TreeMap<>();s.getValues().forEach(v->p.put(v.property().getName(),v.valueName()));if(p.isEmpty())return n;return n+"["+String.join(",",p.entrySet().stream().map(v->v.getKey()+"="+v.getValue()).toList())+"]";}
 static String mask(VoxelShape shape,int axis){boolean[] m=new boolean[256];for(var b:shape.toAabbs()){double[] lo={b.minX,b.minY,b.minZ},hi={b.maxX,b.maxY,b.maxZ};int a=(axis+1)%3,c=(axis+2)%3;int l=(int)Math.round(lo[a]*16),r=(int)Math.round(hi[a]*16),t=(int)Math.round(lo[c]*16),d=(int)Math.round(hi[c]*16);if(l<0||r>16||t<0||d>16||Math.abs(lo[a]*16-l)>1e-6||Math.abs(hi[a]*16-r)>1e-6||Math.abs(lo[c]*16-t)>1e-6||Math.abs(hi[c]*16-d)>1e-6)throw new IllegalStateException("Non-grid occlusion shape");for(int y=t;y<d;y++)for(int x=l;x<r;x++)m[y*16+x]=true;}StringBuilder out=new StringBuilder();for(int i=0;i<256;i+=4){int n=0;for(int j=0;j<4;j++)if(m[i+j])n|=1<<j;out.append(Integer.toHexString(n));}return out.toString();}
 static int dim=12, height=8;
 static int at(int x,int y,int z){return (y*dim+z)*dim+x;}
 static boolean inside(int x,int y,int z){return x>=0&&x<dim&&y>=0&&y<height&&z>=0&&z<dim;}
 static int[] propagate(List<BlockState> states,int[] cells,int[] sources){int[] levels=sources.clone();ArrayDeque<Integer> q=new ArrayDeque<>();for(int i=0;i<levels.length;i++)if(levels[i]>0)q.add(i);while(!q.isEmpty()){int i=q.removeFirst(),x=i%dim,z=i/dim%dim,y=i/(dim*dim);for(Direction d:DIR){int nx=x+d.getStepX(),ny=y+d.getStepY(),nz=z+d.getStepZ();if(!inside(nx,ny,nz))continue;int j=at(nx,ny,nz),a=levels[i];BlockState aa=states.get(cells[i]),bb=states.get(cells[j]);int cost=LightEngine.getLightDampeningInto(aa,bb,d,Math.max(1,bb.getLightDampening()));int v=Math.max(0,a-cost);if(v>levels[j]){levels[j]=v;q.addLast(j);}}}return levels;}
 static int find(List<BlockState> states,String key){for(int i=0;i<states.size();i++)if(name(states.get(i)).equals(key))return i;throw new IllegalArgumentException(key);}
 static void writeArr(DataOutputStream o,int[] a)throws Exception{for(int n:a)o.writeShort(n);}
 public static void main(String[] args)throws Exception{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();Path out=Path.of(args[0]);List<BlockState> states=new ArrayList<>();
  for(String n:NAMES)states.addAll(BuiltInRegistries.BLOCK.getValue(Identifier.parse("minecraft:"+n)).getStateDefinition().getPossibleStates());states.sort(Comparator.comparing((BlockState b)->Set.of("minecraft:deepslate","minecraft:gravel","minecraft:copper_ore","minecraft:raw_copper_block").contains(BuiltInRegistries.BLOCK.getKey(b.getBlock()).toString())).thenComparing(RuntimeLightProfilesOracle::name));
  var edge=ChunkSkyLightSources.class.getDeclaredMethod("isEdgeOccluded",BlockState.class,BlockState.class);edge.setAccessible(true);
  try(PrintWriter w=new PrintWriter(Files.newBufferedWriter(out.resolve("states.tsv")))){for(int i=0;i<states.size();i++){BlockState s=states.get(i);w.printf("%d\t%s\t%d\t%d\t%b\t%b\t%b\t%b\t%b",i,name(s),s.getLightEmission(),s.getLightDampening(),s.propagatesSkylightDown(),s.canOcclude(),s.useShapeForLightOcclusion(),s.isSolidRender(),s.isAir());for(int d=0;d<6;d++)w.print("\t"+mask(LightEngine.getOcclusionShape(s,DIR[d]),d/2));w.println();}}
  try(OutputStream o=new BufferedOutputStream(Files.newOutputStream(out.resolve("pairs.bin")))){for(BlockState a:states)for(BlockState b:states)for(Direction d:DIR){o.write(LightEngine.getLightDampeningInto(a,b,d,Math.max(1,b.getLightDampening())));o.write(Shapes.faceShapeOccludes(LightEngine.getOcclusionShape(a,d),LightEngine.getOcclusionShape(b,d.getOpposite()))?1:0);o.write(d==Direction.DOWN&&(boolean)edge.invoke(null,a,b)?1:0);}}
  var air=find(states,"minecraft:air");var stone=find(states,"minecraft:stone");var glass=find(states,"minecraft:glass");var glow=find(states,"minecraft:glowstone");var torch=find(states,"minecraft:torch");var slab=find(states,"minecraft:oak_slab[type=bottom,waterlogged=false]");var top=find(states,"minecraft:oak_slab[type=top,waterlogged=false]");var leaves=find(states,"minecraft:oak_leaves[distance=7,persistent=false,waterlogged=false]");int[] cells=new int[dim*dim*height];Arrays.fill(cells,air);
  for(int z=1;z<dim-1;z++)for(int x=1;x<dim-1;x++){cells[at(x,0,z)]=stone;if(x>=2&&x<=9&&z>=2&&z<=9)cells[at(x,6,z)]=stone;}
  for(int y=1;y<6;y++){for(int x=2;x<=9;x++){cells[at(x,y,2)]=stone;cells[at(x,y,9)]=stone;}for(int z=2;z<=9;z++){cells[at(2,y,z)]=stone;cells[at(9,y,z)]=stone;}}
  cells[at(5,6,5)]=glass;cells[at(6,6,5)]=slab;cells[at(7,6,5)]=top;cells[at(8,6,5)]=leaves;cells[at(5,3,5)]=glow;cells[at(7,1,7)]=torch;cells[at(5,1,2)]=air;cells[at(5,2,2)]=air;
  int[] blockSource=new int[cells.length],skySource=new int[cells.length];for(int i=0;i<cells.length;i++)blockSource[i]=states.get(cells[i]).getLightEmission();
  for(int x=0;x<dim;x++)for(int z=0;z<dim;z++){BlockState above=states.get(air);for(int y=height-1;y>=0;y--){int i=at(x,y,z);BlockState cur=states.get(cells[i]);if((boolean)edge.invoke(null,above,cur))break;skySource[i]=15;above=cur;}}
  try(DataOutputStream o=new DataOutputStream(new BufferedOutputStream(Files.newOutputStream(out.resolve("fixture.bin"))))){o.writeInt(dim);o.writeInt(height);writeArr(o,cells);writeArr(o,blockSource);writeArr(o,skySource);writeArr(o,propagate(states,cells,blockSource));writeArr(o,propagate(states,cells,skySource));}
  Files.writeString(out.resolve("summary.txt"),"states="+states.size()+" pairs="+(states.size()*states.size()*6)+" fixture_cells="+cells.length+"\n");
 }
}

