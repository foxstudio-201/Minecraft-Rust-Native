import net.minecraft.client.ScrollWheelHandler;
public class ScrollOracle {
 public static void main(String[] args){
  double[][] events={{0,.25},{0,.25},{0,.25},{0,.25},{0,-1},{0,-.8},{0,.4},{0,.6},{1,0},{-1,0},{0,5},{0,-5},{.3,.3},{.7,.7},{0,-.02}};
  for(int log:new int[]{-200,-100,0,30,100}) for(boolean discrete:new boolean[]{false,true}){
   ScrollWheelHandler h=new ScrollWheelHandler();int sel=0;
   for(double[] e:events){
    double m=Math.pow(10.0,log/100.0),x=(discrete?Math.signum(e[0]):e[0])*m,y=(discrete?Math.signum(e[1]):e[1])*m;
    var v=h.onMouseScroll(x,y);int d=(v.y==0?-v.x:v.y);
    if(d!=0)sel=ScrollWheelHandler.getNextScrollWheelSelection(d,sel,9);
    System.out.printf(java.util.Locale.ROOT,"%d\t%b\t%.17g\t%.17g\t%d%n",log,discrete,e[0],e[1],sel);
   }
  }
 }
}
