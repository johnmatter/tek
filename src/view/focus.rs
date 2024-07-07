use crate::*;

//trait Focus<T> {
    //fn focused     (&self) -> &T;
    //fn focused_mut (&mut self) -> &mut T;
    //fn focus       (&mut self, value: T) -> &mut T;
    //fn focus_next  (&mut self) -> &mut T;
    //fn focus_prev  (&mut self) -> &mut T;
    //fn focus_enter (&mut self) -> &mut T;
    //fn focus_exit  (&mut self) -> &mut T;
//}

//enum AppSection {
    //Grid,
    //Sequence,
    //Chain,
//}

//impl Focus<Self> for (AppSection, bool) {
    //fn focused (&self) -> &Self {
        //self
    //}
    //fn focused_mut (&mut self) -> &mut Self {
        //self
    //}
    //fn focus (&mut self, value: Self) -> &mut Self {
        //*self = value;
        //self
    //}
    //fn focus_prev (&mut self) -> &mut Self {
        //self.focus((match self.0 {
            //AppSection::Grid     => AppSection::Chain,
            //AppSection::Sequence => AppSection::Grid,
            //AppSection::Chain    => AppSection::Sequence,
        //}, self.1))
    //}
    //fn focus_next (&mut self) -> &mut Self {
        //self.focus((match self.0 {
            //AppSection::Grid     => AppSection::Sequence,
            //AppSection::Sequence => AppSection::Chain,
            //AppSection::Chain    => AppSection::Grid,
        //}, self.1))
    //}
//}

/*

App(
  Column(
    Transport(
      Row(PLAY, REC, DUB, MON, BPM, SYNC, QUANT, _, TIME, BBT),
      RowOrColumn(
        Grid,
        
      )

<App>
  <Transport />
  <Grid>
    <Chains>
App
 \ (Transport)
 \ Grid
   \ Chains
   \ Sequencer + Chain

*/
